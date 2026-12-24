//! GLSL の壁紙の `@lua`（#174）: Lua で描いた絵を、`iChannel` で読むテクスチャーにする。
//!
//! - 毎フレーム、どのパスよりも先に描く。どのパスからも同じフレームの絵を読める
//! - 透明から描き始め、色にアルファを掛けた形（premultiplied）で残す。背景との合成は
//!   `lua.rgb + bg * (1.0 - lua.a)`
//! - 出力ごとに 1 枚持つ。サイズは描画するバッファーのピクセルで、変わったら透明から作り直す
//! - 形式は RGBA16F。描き込めなければ RGBA8（`kept_frame`）

use crate::buffers::Samplers;
use crate::directive::Sampler;
use crate::kept_frame::{KeptFrame, Spec};
use crate::render::Renderer;
use crate::script::{DrawList, Script};

pub struct LuaLayer {
    script: Script,
    /// `-- @keep`: 透明に戻さず、前のフレームの絵の上に描く。
    keep: bool,
    spec: Spec,
    target: KeptFrame,
    samplers: Samplers,
}

impl LuaLayer {
    /// `mipmap` は、どれかのパスが `filter=mipmap` で読むか。RGBA16F で作れずに RGBA8 にしたときは、
    /// その理由も返す。
    pub fn new(
        gl: &glow::Context,
        script: Script,
        keep: bool,
        mipmap: bool,
        size: (u32, u32),
    ) -> Result<(Self, Option<String>), String> {
        let spec = Spec::lua_layer(mipmap);
        let samplers = Samplers::new(gl, true)?;
        let (target, fallback) = match KeptFrame::new(gl, size, spec) {
            Ok(t) => t,
            Err(e) => {
                samplers.delete(gl);
                return Err(e);
            }
        };
        let layer = Self {
            script,
            keep,
            spec,
            target,
            samplers,
        };
        Ok((layer, fallback))
    }

    pub fn script(&self) -> &Script {
        &self.script
    }

    /// サイズが変わっていれば、テクスチャーを透明から作り直す。作れなければ、今のものを残してエラーを返す。
    pub fn resize(&mut self, gl: &glow::Context, size: (u32, u32)) -> Result<(), String> {
        if size != self.target.size() {
            let (new, _) = KeptFrame::new(gl, size, self.spec)?;
            std::mem::replace(&mut self.target, new).delete(gl);
        }
        Ok(())
    }

    /// `Script::frame` の描画命令を描く。`screen` はスクリプトの座標系のサイズ。
    /// 描き終えると、いまつないである framebuffer に戻す。
    pub fn draw(
        &self,
        renderer: &mut Renderer,
        dl: &DrawList,
        screen: (u32, u32),
    ) -> Result<(), String> {
        renderer.begin(self.target.size(), screen);
        renderer.submit_layer(dl, self.script.images(), &self.target, self.keep)?;
        self.target.generate_mipmap(renderer.gl());
        Ok(())
    }

    pub fn texture(&self) -> glow::Texture {
        self.target.texture()
    }

    pub fn sampler(&self, s: Sampler) -> glow::Sampler {
        self.samplers.get(s)
    }

    pub fn size(&self) -> (u32, u32) {
        self.target.size()
    }

    pub fn delete(self, gl: &glow::Context) {
        self.target.delete(gl);
        self.samplers.delete(gl);
    }
}
