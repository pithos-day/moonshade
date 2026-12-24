//! シェーダーの壁紙のバッファー（Buffer A〜D、#57）の GPU 側。
//!
//! - 形式は RGBA32F（Shadertoy の 2D のバッファーと同じ）。描き込むには `GL_EXT_color_buffer_float` が要る。
//!   宣言に `format=rgba16f` と書いたバッファーは RGBA16F にする（#177）
//! - バッファーごとにテクスチャーを 2 枚持ち、前のフレームの結果を読みながら、もう 1 枚へ描く
//! - 出力ごとに持つ。サイズは、描画するバッファーのピクセルに宣言の `scale=` を掛けたもの（既定は 1、#177）。
//!   サイズが変わったら、重なる範囲を左下から写す
//! - バッファーを読むときの filter・wrap はチャンネルごとに違うので、sampler オブジェクトで決める。
//!   RGBA32F は、`GL_OES_texture_float_linear` がなければ、linear・mipmap を nearest にする（Shadertoy と同じ）

use glow::HasContext;

use crate::directive::{BUFFER_NAMES, BufferFormat, BufferOptions, Filter, Sampler, Wrap};
use crate::kept_frame::half_float_renderable;

/// 宣言されたバッファーの形式に描けるか確かめる。描ければ、RGBA32F を線形フィルターで読めるか
/// （`GL_OES_texture_float_linear`）を返す。
pub fn check_support(
    gl: &glow::Context,
    options: &[Option<BufferOptions>; 4],
) -> Result<bool, String> {
    let ext = gl.supported_extensions();
    check_extensions(|e| ext.contains(e), options)
}

fn check_extensions(
    has: impl Fn(&str) -> bool,
    options: &[Option<BufferOptions>; 4],
) -> Result<bool, String> {
    let uses = |f| options.iter().flatten().any(|o| o.format == f);
    if uses(BufferFormat::Rgba32f) && !has("GL_EXT_color_buffer_float") {
        return Err(
            "buffers (@bufferA to @bufferD) need GL_EXT_color_buffer_float \
             to render to RGBA32F textures, which is not available"
                .into(),
        );
    }
    if uses(BufferFormat::Rgba16f) && !half_float_renderable(&has) {
        return Err(
            "buffers with format=rgba16f need GL_EXT_color_buffer_float or \
             GL_EXT_color_buffer_half_float, neither of which is available"
                .into(),
        );
    }
    Ok(has("GL_OES_texture_float_linear"))
}

/// ピクセル数に倍率を掛けて丸める（`--scale` と、バッファーの `scale=`）。
pub fn scaled_px(px: u32, scale: f64) -> u32 {
    ((px as f64 * scale).round() as u32).max(1)
}

fn internal_format(f: BufferFormat) -> (u32, &'static str) {
    match f {
        BufferFormat::Rgba32f => (glow::RGBA32F, "RGBA32F"),
        BufferFormat::Rgba16f => (glow::RGBA16F, "RGBA16F"),
    }
}

/// 1 つのバッファー。
struct Buffer {
    tex: [glow::Texture; 2],
    fbo: [glow::Framebuffer; 2],
    /// 最後に描き終えた方（読む方）。
    current: usize,
    /// ミップマップを作るか（どれかのパスが mipmap で読み、線形フィルターで読める）。
    mipmap: bool,
    options: BufferOptions,
    size: (u32, u32),
}

/// 1 つの出力のバッファーのすべて。
pub struct BufferSet {
    /// 描画するバッファー（画面）のピクセルサイズ。`scale=` を掛ける前のもの。
    screen: (u32, u32),
    bufs: [Option<Buffer>; 4],
    /// RGBA32F のバッファーを読む sampler。
    samplers: Samplers,
    /// RGBA16F のバッファーを読む sampler。いつも線形フィルターを使える。
    half_samplers: Samplers,
}

/// ミップマップのすべての段の数。
pub fn mip_levels(size: (u32, u32)) -> i32 {
    (32 - size.0.max(size.1).max(1).leading_zeros()) as i32
}

/// 前に溜まったエラーを消す（下で、作ったものだけのエラーを見るため）。
/// コンテキストを失ったときにエラーが出続けても止まらないように、回数を限る。
fn drain_errors(gl: &glow::Context) {
    for _ in 0..16 {
        if unsafe { gl.get_error() } == glow::NO_ERROR {
            break;
        }
    }
}

impl Buffer {
    /// 0 で塗った 2 枚のテクスチャーを作る。`screen` は `scale=` を掛ける前のサイズ。
    fn new(
        gl: &glow::Context,
        name: &str,
        screen: (u32, u32),
        options: BufferOptions,
        mipmap: bool,
    ) -> Result<Self, String> {
        let size = (
            scaled_px(screen.0, options.scale),
            scaled_px(screen.1, options.scale),
        );
        let (internal, format) = internal_format(options.format);
        let levels = if mipmap { mip_levels(size) } else { 1 };
        let mut tex = Vec::with_capacity(2);
        let mut fbo = Vec::with_capacity(2);
        let result = (|| unsafe {
            for _ in 0..2 {
                let t = gl.create_texture()?;
                tex.push(t);
                gl.bind_texture(glow::TEXTURE_2D, Some(t));
                gl.tex_storage_2d(
                    glow::TEXTURE_2D,
                    levels,
                    internal,
                    size.0 as i32,
                    size.1 as i32,
                );
                // sampler で上書きするが、sampler を使わずに読んだときにも完全なテクスチャーにしておく。
                gl.tex_parameter_i32(
                    glow::TEXTURE_2D,
                    glow::TEXTURE_MIN_FILTER,
                    glow::NEAREST as i32,
                );
                gl.tex_parameter_i32(
                    glow::TEXTURE_2D,
                    glow::TEXTURE_MAG_FILTER,
                    glow::NEAREST as i32,
                );
                let f = gl.create_framebuffer()?;
                fbo.push(f);
                gl.bind_framebuffer(glow::FRAMEBUFFER, Some(f));
                gl.framebuffer_texture_2d(
                    glow::FRAMEBUFFER,
                    glow::COLOR_ATTACHMENT0,
                    glow::TEXTURE_2D,
                    Some(t),
                    0,
                );
                let status = gl.check_framebuffer_status(glow::FRAMEBUFFER);
                if status != glow::FRAMEBUFFER_COMPLETE {
                    return Err(format!(
                        "cannot create {name} ({}x{} {format}): framebuffer is incomplete (0x{status:X})",
                        size.0, size.1
                    ));
                }
                gl.clear_color(0.0, 0.0, 0.0, 0.0);
                gl.clear(glow::COLOR_BUFFER_BIT);
                // tex_storage_2d の中身は不定なので、ミップマップの段も 0 にしておく
                // （最初のフレームで自分を mipmap で読んだときに、不定な値が残り続けないように）。
                if levels > 1 {
                    gl.generate_mipmap(glow::TEXTURE_2D);
                }
            }
            // VRAM が足りないときなど。
            match gl.get_error() {
                glow::NO_ERROR => Ok(()),
                e => Err(format!(
                    "cannot create {name} ({}x{} {format}, GL error 0x{e:X})",
                    size.0, size.1
                )),
            }
        })();
        unsafe {
            gl.bind_texture(glow::TEXTURE_2D, None);
            gl.bind_framebuffer(glow::FRAMEBUFFER, None);
        }
        match result {
            Ok(()) => Ok(Self {
                tex: [tex[0], tex[1]],
                fbo: [fbo[0], fbo[1]],
                current: 0,
                mipmap,
                options,
                size,
            }),
            Err(e) => {
                unsafe {
                    for t in tex {
                        gl.delete_texture(t);
                    }
                    for f in fbo {
                        gl.delete_framebuffer(f);
                    }
                }
                Err(e)
            }
        }
    }

    fn generate_mipmap(&self, gl: &glow::Context, i: usize) {
        if self.mipmap {
            unsafe {
                gl.bind_texture(glow::TEXTURE_2D, Some(self.tex[i]));
                gl.generate_mipmap(glow::TEXTURE_2D);
                gl.bind_texture(glow::TEXTURE_2D, None);
            }
        }
    }

    fn delete(self, gl: &glow::Context) {
        unsafe {
            for t in self.tex {
                gl.delete_texture(t);
            }
            for f in self.fbo {
                gl.delete_framebuffer(f);
            }
        }
    }
}

const FILTERS: [Filter; 3] = [Filter::Nearest, Filter::Linear, Filter::Mipmap];
const WRAPS: [Wrap; 2] = [Wrap::Clamp, Wrap::Repeat];

fn sampler_index(s: Sampler) -> usize {
    let f = FILTERS.iter().position(|f| *f == s.filter).unwrap_or(0);
    let w = WRAPS.iter().position(|w| *w == s.wrap).unwrap_or(0);
    f * WRAPS.len() + w
}

/// filter（nearest・linear・mipmap）× wrap（clamp・repeat）の sampler。
pub struct Samplers([glow::Sampler; 6]);

impl Samplers {
    /// `linear` が false なら、線形フィルターで読めないテクスチャーのために、どれも nearest にする。
    pub fn new(gl: &glow::Context, linear: bool) -> Result<Self, String> {
        let mut samplers = Vec::with_capacity(6);
        for filter in FILTERS {
            for wrap in WRAPS {
                let s = unsafe { gl.create_sampler()? };
                // 線形フィルターで読めなければ、Shadertoy と同じく nearest にする。
                let filter = if linear { filter } else { Filter::Nearest };
                let (min, mag) = match filter {
                    Filter::Nearest => (glow::NEAREST, glow::NEAREST),
                    Filter::Linear => (glow::LINEAR, glow::LINEAR),
                    Filter::Mipmap => (glow::LINEAR_MIPMAP_LINEAR, glow::LINEAR),
                };
                let wrap = match wrap {
                    Wrap::Clamp => glow::CLAMP_TO_EDGE,
                    Wrap::Repeat => glow::REPEAT,
                } as i32;
                unsafe {
                    gl.sampler_parameter_i32(s, glow::TEXTURE_MIN_FILTER, min as i32);
                    gl.sampler_parameter_i32(s, glow::TEXTURE_MAG_FILTER, mag as i32);
                    gl.sampler_parameter_i32(s, glow::TEXTURE_WRAP_S, wrap);
                    gl.sampler_parameter_i32(s, glow::TEXTURE_WRAP_T, wrap);
                }
                samplers.push(s);
            }
        }
        Ok(Self(samplers.try_into().unwrap_or_else(|_| unreachable!())))
    }

    pub fn get(&self, s: Sampler) -> glow::Sampler {
        self.0[sampler_index(s)]
    }

    pub fn delete(self, gl: &glow::Context) {
        for s in self.0 {
            unsafe { gl.delete_sampler(s) };
        }
    }
}

impl BufferSet {
    /// `options` が Some のバッファーを作る。`screen` は描画するバッファー（画面）のピクセルサイズ、
    /// `mipmap` はどれかのパスが mipmap で読むバッファー。
    /// `float_linear` は `check_support` の結果。
    pub fn new(
        gl: &glow::Context,
        screen: (u32, u32),
        options: [Option<BufferOptions>; 4],
        mipmap: [bool; 4],
        float_linear: bool,
    ) -> Result<Self, String> {
        drain_errors(gl);
        let mut set = Self {
            screen,
            bufs: Default::default(),
            samplers: Samplers::new(gl, float_linear)?,
            half_samplers: Samplers::new(gl, true)?,
        };
        for i in 0..4 {
            let Some(o) = options[i] else { continue };
            let linear = float_linear || o.format == BufferFormat::Rgba16f;
            match Buffer::new(gl, BUFFER_NAMES[i], screen, o, mipmap[i] && linear) {
                Ok(b) => set.bufs[i] = Some(b),
                Err(e) => {
                    set.delete(gl);
                    return Err(e);
                }
            }
        }
        Ok(set)
    }

    /// バッファー `i` のピクセルサイズ（`scale=` を掛けたもの）。
    pub fn size(&self, i: usize) -> Option<(u32, u32)> {
        self.bufs[i].as_ref().map(|b| b.size)
    }

    /// 描画するバッファー（画面）のサイズを変える。重なる範囲（左下から）の中身を写し、ほかは 0 にする（Shadertoy と同じ）。
    /// 作れなければ、今のバッファーを残してエラーを返す。
    pub fn resize(&mut self, gl: &glow::Context, screen: (u32, u32)) -> Result<(), String> {
        if screen == self.screen {
            return Ok(());
        }
        drain_errors(gl);
        let mut new: [Option<Buffer>; 4] = Default::default();
        for i in 0..4 {
            let Some(old) = &self.bufs[i] else { continue };
            match Buffer::new(gl, BUFFER_NAMES[i], screen, old.options, old.mipmap) {
                Ok(b) => new[i] = Some(b),
                Err(e) => {
                    for b in new.into_iter().flatten() {
                        b.delete(gl);
                    }
                    return Err(e);
                }
            }
        }
        for (old, new) in self.bufs.iter_mut().zip(new) {
            let (Some(o), Some(mut n)) = (old.take(), new) else {
                continue;
            };
            n.current = o.current;
            let (w, h) = (n.size.0.min(o.size.0) as i32, n.size.1.min(o.size.1) as i32);
            for t in 0..2 {
                unsafe {
                    gl.bind_framebuffer(glow::READ_FRAMEBUFFER, Some(o.fbo[t]));
                    gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER, Some(n.fbo[t]));
                    gl.blit_framebuffer(
                        0,
                        0,
                        w,
                        h,
                        0,
                        0,
                        w,
                        h,
                        glow::COLOR_BUFFER_BIT,
                        glow::NEAREST,
                    );
                }
                n.generate_mipmap(gl, t);
            }
            o.delete(gl);
            *old = Some(n);
        }
        unsafe { gl.bind_framebuffer(glow::FRAMEBUFFER, None) };
        self.screen = screen;
        Ok(())
    }

    /// バッファー `i` の読む方のテクスチャー（前に描き終えた方）。
    pub fn texture(&self, i: usize) -> Option<glow::Texture> {
        self.bufs[i].as_ref().map(|b| b.tex[b.current])
    }

    /// バッファー `i` を読む sampler。
    pub fn sampler(&self, i: usize, s: Sampler) -> glow::Sampler {
        let half = self.bufs[i]
            .as_ref()
            .is_some_and(|b| b.options.format == BufferFormat::Rgba16f);
        if half {
            self.half_samplers.get(s)
        } else {
            self.samplers.get(s)
        }
    }

    /// バッファー `i` の、読まない方へ描き始める。
    pub fn begin(&self, gl: &glow::Context, i: usize) {
        if let Some(b) = &self.bufs[i] {
            unsafe { gl.bind_framebuffer(glow::FRAMEBUFFER, Some(b.fbo[1 - b.current])) };
        }
    }

    /// バッファー `i` を描き終える。描いた方を読む方にして、要ればミップマップを作る。
    pub fn end(&mut self, gl: &glow::Context, i: usize) {
        unsafe { gl.bind_framebuffer(glow::FRAMEBUFFER, None) };
        if let Some(b) = &mut self.bufs[i] {
            b.current = 1 - b.current;
            b.generate_mipmap(gl, b.current);
        }
    }

    pub fn delete(self, gl: &glow::Context) {
        for b in self.bufs.into_iter().flatten() {
            b.delete(gl);
        }
        self.samplers.delete(gl);
        self.half_samplers.delete(gl);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mip_levels_cover_down_to_one_pixel() {
        assert_eq!(mip_levels((1, 1)), 1);
        assert_eq!(mip_levels((2, 1)), 2);
        assert_eq!(mip_levels((1920, 1080)), 11);
        assert_eq!(mip_levels((3840, 2160)), 12);
        assert_eq!(mip_levels((4096, 16)), 13);
    }

    #[test]
    fn extensions_are_checked_for_the_formats_in_use() {
        let of = |format| Some(BufferOptions { format, scale: 1.0 });
        let full = of(BufferFormat::Rgba32f);
        let half = of(BufferFormat::Rgba16f);
        let check = |exts: &[&str], options| check_extensions(|e| exts.contains(&e), &options);
        let float = "GL_EXT_color_buffer_float";
        let half_float = "GL_EXT_color_buffer_half_float";
        let linear = "GL_OES_texture_float_linear";
        assert_eq!(check(&[float], [full, half, None, None]), Ok(false));
        assert_eq!(check(&[float, linear], [full, None, None, None]), Ok(true));
        // RGBA16F だけなら、half_float の拡張機能だけでも描ける。
        assert_eq!(check(&[half_float], [half, None, None, None]), Ok(false));
        let e = check(&[half_float], [half, full, None, None]).unwrap_err();
        assert!(e.contains("RGBA32F"), "{e}");
        let e = check(&[linear], [None, half, None, None]).unwrap_err();
        assert!(e.contains("format=rgba16f"), "{e}");
    }

    #[test]
    fn every_sampler_has_its_own_slot() {
        let mut seen = std::collections::HashSet::new();
        for filter in FILTERS {
            for wrap in WRAPS {
                let i = sampler_index(Sampler {
                    filter,
                    wrap,
                    vflip: false,
                });
                assert!(i < 6);
                assert!(seen.insert(i));
            }
        }
    }
}
