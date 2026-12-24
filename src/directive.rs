//! 壁紙のファイルの先頭のコメントに書く、画像（#36）とバッファー（#57）の指定。
//!
//! ```glsl
//! // @iChannel0 photo.jpg
//! // @iChannel1 "my noise.png" filter=nearest wrap=clamp vflip=false
//! // @bufferA a.glsl
//! // @bufferB blur.glsl format=rgba16f scale=0.5
//! // @common common.glsl
//! // @iChannel2 bufferA filter=nearest
//! // @iChannel3 noise3d-rgba
//! // @iChannel2 audio
//! // @iChannel0 sky.jpg type=cubemap
//! // @cubemapA cube.glsl
//! // @iChannel1 cubemapA filter=mipmap
//! // @lua petals.lua
//! // @iChannel3 lua
//! ```
//!
//! ```lua
//! -- @image bg photo.jpg filter=linear
//! -- @keep
//! ```
//!
//! どちらの壁紙にも、対応する moonshade の版を `@moonshade 1` か `@moonshade 1.2` と書ける（#165）。
//!
//! - ファイルの先頭から、コメント（行コメント・ブロックコメント）と空行が続く間に書く。
//!   それより後ろの行コメントに書いた指定はエラーにする
//! - 大文字・小文字を問わず `@ichannel` か `@image` で始まる名前（シェーダーでは `@buffer`・`@common`・`@cubemap` も、
//!   Lua では `@keep` も、どちらでも `@moonshade` も）と、シェーダーの `@lua` だけを指定として確かめる。それ以外の `@author` などは、ただのコメントとして無視する

use std::path::{Path, PathBuf};

use crate::noise::Noise;

/// どちらの壁紙のファイルか。コメントの書き方と、使える指定が違う。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Syntax {
    Glsl,
    Lua,
}

impl Syntax {
    fn line_comment(self) -> &'static str {
        match self {
            Syntax::Glsl => "//",
            Syntax::Lua => "--",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Filter {
    Nearest,
    Linear,
    Mipmap,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wrap {
    Clamp,
    Repeat,
}

/// テクスチャーの設定。シェーダーの既定は filter=mipmap、wrap=repeat、vflip=true。
/// Lua の既定は filter=mipmap、wrap=clamp で、vflip は指定できない（常に false）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sampler {
    pub filter: Filter,
    pub wrap: Wrap,
    /// 画像の上下を反転してテクスチャーにする。シェーダーの座標は左下が原点なので、
    /// true なら画像の上が上に来る。Lua の壁紙では指定できない（常に false）。
    pub vflip: bool,
}

impl Default for Sampler {
    fn default() -> Self {
        Self {
            filter: Filter::Mipmap,
            wrap: Wrap::Repeat,
            vflip: true,
        }
    }
}

/// 1 つの画像の指定。
#[derive(Clone, Debug, PartialEq)]
pub struct ImageSpec {
    /// シェーダーはチャンネルの番号（"0"〜"3"）、Lua は画像の名前。
    pub name: String,
    /// 書かれたままのパス。
    pub path: String,
    pub sampler: Sampler,
    /// `type=cubemap`: 正距円筒図法の画像からキューブマップを作り、`samplerCube` で読む（#68）。
    /// シェーダーの壁紙だけ。
    pub cubemap: bool,
    /// 指定を書いた行（1 始まり）。
    pub line: usize,
}

impl ImageSpec {
    /// 壁紙のファイルからの相対パスや `~/` を解決したパス。
    pub fn resolve(&self, wallpaper: &Path) -> PathBuf {
        resolve_path(&self.path, wallpaper, std::env::var_os("HOME").as_deref())
    }
}

/// バッファーの名前（`bufferA`〜`bufferD`）。添字は 0〜3。
pub const BUFFER_NAMES: [&str; 4] = ["bufferA", "bufferB", "bufferC", "bufferD"];

/// バッファーのテクスチャーの形式（`@bufferA a.glsl format=rgba16f`、#177）。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BufferFormat {
    /// Shadertoy のバッファーと同じ。
    #[default]
    Rgba32f,
    Rgba16f,
}

/// `scale=` に書ける範囲（#177）。
pub const BUFFER_SCALE: std::ops::RangeInclusive<f64> = 0.125..=1.0;

/// バッファーの宣言（`@bufferA`〜`@bufferD`）に書けるオプション（#177）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BufferOptions {
    pub format: BufferFormat,
    /// 描画するバッファー（画面）のピクセルサイズに対する、縦横の倍率。
    pub scale: f64,
}

impl Default for BufferOptions {
    fn default() -> Self {
        Self {
            format: BufferFormat::default(),
            scale: 1.0,
        }
    }
}

/// `@iChannelN bufferA` のように、チャンネルにバッファーを渡す指定。
#[derive(Clone, Debug, PartialEq)]
pub struct BufferRef {
    /// チャンネルの番号（0〜3）。
    pub channel: usize,
    /// バッファーの添字（A = 0〜D = 3）。
    pub buffer: usize,
    /// filter と wrap だけを使う。既定は linear・clamp（Shadertoy でバッファーを選んだときの既定）。
    pub sampler: Sampler,
    pub line: usize,
}

/// キューブマップに描くパス（Shadertoy の Cubemap A、#72）の名前。
pub const CUBEMAP_NAME: &str = "cubemapA";

/// `@iChannelN cubemapA` のように、チャンネルに Cubemap A を渡す指定（#72）。
#[derive(Clone, Debug, PartialEq)]
pub struct CubemapRef {
    /// チャンネルの番号（0〜3）。
    pub channel: usize,
    /// filter だけを使う。既定は linear（Shadertoy で Cubemap A を選んだときの既定）。
    pub sampler: Sampler,
    pub line: usize,
}

/// チャンネルにキーボードの入力を渡す指定の名前（#69）。
pub const KEYBOARD: &str = "keyboard";

/// `@iChannelN keyboard` のように、チャンネルにキーボードの入力を渡す指定。設定は書けない
/// （Shadertoy と同じく nearest・clamp で読む）。
#[derive(Clone, Debug, PartialEq)]
pub struct KeyboardRef {
    /// チャンネルの番号（0〜3）。
    pub channel: usize,
    pub line: usize,
}

/// チャンネルに PC で鳴っている音を渡す指定の名前（#81）。
pub const AUDIO: &str = "audio";

/// `@iChannelN audio` のように、チャンネルに音のスペクトルと波形を渡す指定（#81）。設定は書けない
/// （Shadertoy と同じく linear・clamp で読む）。
#[derive(Clone, Debug, PartialEq)]
pub struct AudioRef {
    /// チャンネルの番号（0〜3）。
    pub channel: usize,
    pub line: usize,
}

/// Lua の絵を読むチャンネルの指定と、Lua のファイルの指定（`@lua`）の名前（#174）。
pub const LUA: &str = "lua";

/// `@iChannelN lua` のように、チャンネルに `@lua` の絵を渡す指定（#174）。
#[derive(Clone, Debug, PartialEq)]
pub struct LuaRef {
    /// チャンネルの番号（0〜3）。
    pub channel: usize,
    /// filter と wrap だけを使う。既定はバッファーと同じ linear・clamp。
    pub sampler: Sampler,
    pub line: usize,
}

/// 組み込みの 3D ノイズの名前（#70）。
pub const NOISE_NAMES: [(&str, Noise); 2] =
    [("noise3d-grey", Noise::Grey), ("noise3d-rgba", Noise::Rgba)];

/// `@iChannelN noise3d-rgba` のように、チャンネルに組み込みの 3D ノイズを渡す指定（#70）。
#[derive(Clone, Debug, PartialEq)]
pub struct NoiseRef {
    /// チャンネルの番号（0〜3）。
    pub channel: usize,
    pub noise: Noise,
    /// filter と wrap だけを使う。既定は mipmap・repeat。
    pub sampler: Sampler,
    pub line: usize,
}

/// `@bufferA a.glsl`・`@common common.glsl` のように、別のファイルを指す指定。
#[derive(Clone, Debug, PartialEq)]
pub struct FileDecl {
    /// 書かれたままのパス。
    pub path: String,
    pub line: usize,
}

impl FileDecl {
    pub fn resolve(&self, wallpaper: &Path) -> PathBuf {
        resolve_path(&self.path, wallpaper, std::env::var_os("HOME").as_deref())
    }
}

/// `@moonshade` に書く、壁紙が対応する moonshade の版（#165）。マイナーバージョンを省くと 0。
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version {
    pub major: u32,
    pub minor: u32,
}

/// 書かれた `@moonshade` の版と、その行。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VersionDecl {
    pub version: Version,
    pub line: usize,
}

impl Version {
    /// `1` か `1.2` を読む。パッチバージョンや数字でないものは None。
    fn parse(s: &str) -> Option<Self> {
        let number = |t: &str| {
            (!t.is_empty() && t.bytes().all(|b| b.is_ascii_digit()))
                .then(|| t.parse().ok())
                .flatten()
        };
        let (major, minor) = match s.split_once('.') {
            Some((major, minor)) => (number(major)?, number(minor)?),
            None => (number(s)?, 0),
        };
        Some(Self { major, minor })
    }

    /// `CARGO_PKG_VERSION` のような `MAJOR.MINOR.PATCH` から、メジャーとマイナーを読む。
    fn of_package(pkg: &str) -> Self {
        let mut parts = pkg.split('.').map(|t| t.parse().unwrap_or(0));
        Self {
            major: parts.next().unwrap_or(0),
            minor: parts.next().unwrap_or(0),
        }
    }
}

impl std::fmt::Display for Version {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}.{}", self.major, self.minor)
    }
}

/// 壁紙が対応する版が、この本体（`package` は `CARGO_PKG_VERSION` の形）より新しければエラーにする。
fn check_version(decl: Option<VersionDecl>, package: &str) -> Result<(), String> {
    let Some(VersionDecl { version, line }) = decl else {
        return Ok(());
    };
    if version > Version::of_package(package) {
        return Err(format!(
            "{line}: @moonshade: this wallpaper needs moonshade {version} or later (this is {package})"
        ));
    }
    Ok(())
}

/// シェーダーの壁紙のファイルの指定。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GlslHeader {
    pub images: Vec<ImageSpec>,
    pub buffer_refs: Vec<BufferRef>,
    pub keyboard_refs: Vec<KeyboardRef>,
    pub audio_refs: Vec<AudioRef>,
    pub noise_refs: Vec<NoiseRef>,
    pub cubemap_refs: Vec<CubemapRef>,
    pub lua_refs: Vec<LuaRef>,
    /// `@bufferA`〜`@bufferD`。添字はバッファーの添字。
    pub buffers: [Option<FileDecl>; 4],
    /// `@bufferA`〜`@bufferD` のオプション（#177）。宣言していないバッファーでは既定値。
    pub buffer_options: [BufferOptions; 4],
    pub common: Option<FileDecl>,
    /// `@cubemapA`（#72）。
    pub cubemap: Option<FileDecl>,
    /// `@lua`（#174）。
    pub lua: Option<FileDecl>,
    /// `@moonshade`（#165）。書かなければ None（1 とみなす）。
    pub moonshade: Option<VersionDecl>,
}

impl GlslHeader {
    /// `@bufferA`〜`D`・`@common`・`@cubemapA`・`@lua`・`@moonshade` の、最初に書かれた行。どれもなければ None。
    /// どれも Image のファイルにだけ書ける。
    pub fn first_pass_decl(&self) -> Option<(usize, String)> {
        let buffers = self.buffers.iter().enumerate().filter_map(|(i, d)| {
            d.as_ref()
                .map(|d| (d.line, format!("@{}", BUFFER_NAMES[i])))
        });
        let common = self.common.iter().map(|d| (d.line, "@common".to_string()));
        let cubemap = self
            .cubemap
            .iter()
            .map(|d| (d.line, format!("@{CUBEMAP_NAME}")));
        let lua = self.lua.iter().map(|d| (d.line, format!("@{LUA}")));
        let moonshade = self
            .moonshade
            .iter()
            .map(|d| (d.line, "@moonshade".to_string()));
        buffers
            .chain(common)
            .chain(cubemap)
            .chain(lua)
            .chain(moonshade)
            .min_by_key(|(line, _)| *line)
    }

    /// 画像・バッファー・ノイズ・キーボード・音・Cubemap A・Lua の絵の指定のうち、最初に書かれた行。どれもなければ None。
    pub fn first_channel(&self) -> Option<(usize, usize)> {
        let images = self
            .images
            .iter()
            .map(|s| (s.line, s.name.parse().unwrap_or(0)));
        let refs = self.buffer_refs.iter().map(|r| (r.line, r.channel));
        let keyboard = self.keyboard_refs.iter().map(|r| (r.line, r.channel));
        let audio = self.audio_refs.iter().map(|r| (r.line, r.channel));
        let noise = self.noise_refs.iter().map(|r| (r.line, r.channel));
        let cubemap = self.cubemap_refs.iter().map(|r| (r.line, r.channel));
        let lua = self.lua_refs.iter().map(|r| (r.line, r.channel));
        images
            .chain(refs)
            .chain(noise)
            .chain(keyboard)
            .chain(audio)
            .chain(cubemap)
            .chain(lua)
            .min_by_key(|(line, _)| *line)
    }
}

/// 1 行の指定。
enum Item {
    Image(ImageSpec),
    BufferRef(BufferRef),
    KeyboardRef(KeyboardRef),
    AudioRef(AudioRef),
    NoiseRef(NoiseRef),
    CubemapRef(CubemapRef),
    LuaRef(LuaRef),
    Buffer(usize, FileDecl, BufferOptions),
    Common(FileDecl),
    Cubemap(FileDecl),
    /// シェーダーの `@lua`（#174）。
    Lua(FileDecl),
    /// Lua の `@keep`（#83）。値は行番号。
    Keep(usize),
    /// `@moonshade`（#165）。
    Moonshade(VersionDecl),
}

/// Lua の壁紙のファイルの指定。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LuaHeader {
    pub images: Vec<ImageSpec>,
    /// `@keep`: 前のフレームの絵を残す（#83）。
    pub keep: bool,
    /// `@moonshade`（#165）。書かなければ None（1 とみなす）。
    pub moonshade: Option<VersionDecl>,
}

/// 絶対パスはそのまま、先頭の `~/` は `$HOME` に置き換え、それ以外は壁紙のファイルのディレクトリから。
fn resolve_path(path: &str, wallpaper: &Path, home: Option<&std::ffi::OsStr>) -> PathBuf {
    if let (Some(rest), Some(home)) = (path.strip_prefix("~/"), home) {
        return Path::new(home).join(rest);
    }
    let p = Path::new(path);
    if p.is_absolute() {
        return p.to_path_buf();
    }
    wallpaper.parent().unwrap_or(Path::new("")).join(p)
}

/// Lua の壁紙のファイルから画像と `@keep` の指定を読む。エラーは `行番号: 内容` の形で返す。
/// シェーダーの壁紙は `parse_glsl` を使う（ここではバッファーの指定を受け付けない）。
pub fn parse(src: &str, syntax: Syntax) -> Result<LuaHeader, String> {
    parse_for(src, syntax, env!("CARGO_PKG_VERSION"))
}

/// `parse` の本体。`package` は本体の版（`CARGO_PKG_VERSION` の形）。
fn parse_for(src: &str, syntax: Syntax, package: &str) -> Result<LuaHeader, String> {
    let mut h = LuaHeader::default();
    for item in items(src, syntax)? {
        match item {
            Item::Image(spec) => h.images.push(spec),
            Item::Keep(line) => {
                if h.keep {
                    return Err(format!("{line}: @keep is specified twice"));
                }
                h.keep = true;
            }
            Item::Moonshade(d) => set_moonshade(&mut h.moonshade, d)?,
            Item::BufferRef(r) => {
                return Err(format!("{}: buffers can only be used in shaders", r.line));
            }
            // Lua の指定は @image だけなので、ここには来ない。
            Item::KeyboardRef(r) => {
                return Err(format!("{}: keyboard can only be used in shaders", r.line));
            }
            Item::AudioRef(r) => {
                return Err(format!("{}: audio can only be used in shaders", r.line));
            }
            Item::NoiseRef(r) => {
                return Err(format!("{}: noise can only be used in shaders", r.line));
            }
            Item::CubemapRef(CubemapRef { line, .. }) | Item::Cubemap(FileDecl { line, .. }) => {
                return Err(format!("{line}: cubemaps can only be used in shaders"));
            }
            Item::LuaRef(LuaRef { line, .. }) | Item::Lua(FileDecl { line, .. }) => {
                return Err(format!("{line}: @lua can only be used in shaders"));
            }
            Item::Buffer(_, d, _) | Item::Common(d) => {
                return Err(format!("{}: buffers can only be used in shaders", d.line));
            }
        }
    }
    check_version(h.moonshade, package)?;
    Ok(h)
}

fn set_moonshade(slot: &mut Option<VersionDecl>, d: VersionDecl) -> Result<(), String> {
    if slot.is_some() {
        return Err(format!("{}: @moonshade is specified twice", d.line));
    }
    *slot = Some(d);
    Ok(())
}

/// シェーダーの壁紙のファイルから、画像とバッファーの指定を読む。エラーは `行番号: 内容` の形で返す。
pub fn parse_glsl(src: &str) -> Result<GlslHeader, String> {
    parse_glsl_for(src, env!("CARGO_PKG_VERSION"))
}

/// `parse_glsl` の本体。`package` は本体の版（`CARGO_PKG_VERSION` の形）。
fn parse_glsl_for(src: &str, package: &str) -> Result<GlslHeader, String> {
    let mut h = GlslHeader::default();
    for item in items(src, Syntax::Glsl)? {
        match item {
            Item::Image(spec) => h.images.push(spec),
            Item::BufferRef(r) => h.buffer_refs.push(r),
            Item::KeyboardRef(r) => h.keyboard_refs.push(r),
            Item::AudioRef(r) => h.audio_refs.push(r),
            Item::NoiseRef(r) => h.noise_refs.push(r),
            Item::CubemapRef(r) => h.cubemap_refs.push(r),
            Item::LuaRef(r) => h.lua_refs.push(r),
            Item::Buffer(i, d, options) => {
                if h.buffers[i].is_some() {
                    return Err(format!(
                        "{}: @{} is specified twice",
                        d.line, BUFFER_NAMES[i]
                    ));
                }
                h.buffers[i] = Some(d);
                h.buffer_options[i] = options;
            }
            Item::Common(d) => {
                if h.common.is_some() {
                    return Err(format!("{}: @common is specified twice", d.line));
                }
                h.common = Some(d);
            }
            Item::Cubemap(d) => {
                if h.cubemap.is_some() {
                    return Err(format!("{}: @{CUBEMAP_NAME} is specified twice", d.line));
                }
                h.cubemap = Some(d);
            }
            Item::Lua(d) => {
                if h.lua.is_some() {
                    return Err(format!("{}: @{LUA} is specified twice", d.line));
                }
                h.lua = Some(d);
            }
            Item::Moonshade(d) => set_moonshade(&mut h.moonshade, d)?,
            // @keep は Lua の指定としてだけ読むので、ここには来ない。
            Item::Keep(line) => {
                return Err(format!("{line}: @keep can only be used in Lua wallpapers"));
            }
        }
    }
    check_version(h.moonshade, package)?;
    Ok(h)
}

/// 先頭のコメントの指定を、書かれた順に読む。
fn items(src: &str, syntax: Syntax) -> Result<Vec<Item>, String> {
    let mut specs: Vec<Item> = Vec::new();
    // 指定済みのチャンネル（シェーダー）・画像の名前（Lua）。
    let mut names: Vec<String> = Vec::new();
    let mut lines = src.lines().enumerate().map(|(i, raw)| (i + 1, raw.trim()));
    // 先頭のコメント（空行・行コメント・ブロックコメント）を読む。それ以外の行で終わる。
    while let Some((line, t)) = lines.next() {
        if t.is_empty() {
            continue;
        }
        if let Some((end, open_len)) = block_comment_start(t, syntax) {
            // 閉じた行の後ろに何か書いてあれば、先頭のコメントはそこで終わる。
            // 閉じないまま終われば、ファイルの終わりまでがコメント。
            let rest = after_close(&t[open_len..], &end)
                .map(|rest| (line, rest))
                .or_else(|| lines.find_map(|(line, t)| Some((line, after_close(t, &end)?))));
            let Some((line, rest)) = rest.filter(|(_, rest)| !rest.is_empty()) else {
                continue;
            };
            // 後ろの行コメントに書いた指定は、行の頭に書いていないのでエラーにする。
            if let Some(c) = rest.strip_prefix(syntax.line_comment())
                && let Some(name) = directive_name(c, syntax)
            {
                return Err(format!("{line}: @{name} must be at the start of a line"));
            }
            break;
        }
        let Some(c) = t.strip_prefix(syntax.line_comment()) else {
            break;
        };
        let Some(item) = directive(c, syntax, line)? else {
            continue;
        };
        let name = match &item {
            Item::Image(spec) => Some(spec.name.clone()),
            Item::BufferRef(r) => Some(r.channel.to_string()),
            Item::KeyboardRef(r) => Some(r.channel.to_string()),
            Item::AudioRef(r) => Some(r.channel.to_string()),
            Item::NoiseRef(r) => Some(r.channel.to_string()),
            Item::CubemapRef(r) => Some(r.channel.to_string()),
            Item::LuaRef(r) => Some(r.channel.to_string()),
            _ => None,
        };
        if let Some(name) = name {
            if names.contains(&name) {
                return Err(format!(
                    "{line}: {} is specified twice",
                    spec_label(&name, syntax)
                ));
            }
            names.push(name);
        }
        specs.push(item);
    }
    // 先頭のコメントより後ろの指定は、書いた場所の間違いとしてエラーにする。
    // ここではブロックコメントを追わないので、その中の指定もエラーになる。
    for (line, t) in lines {
        if let Some(c) = t.strip_prefix(syntax.line_comment())
            && let Some(name) = directive_name(c, syntax)
        {
            return Err(format!(
                "{line}: @{name} must be in the comments at the top of the file"
            ));
        }
    }
    Ok(specs)
}

/// `t` に終わりの印 `end` があれば、その後ろ（前後の空白を除く）を返す。
fn after_close<'a>(t: &'a str, end: &str) -> Option<&'a str> {
    t.find(end).map(|pos| t[pos + end.len()..].trim())
}

fn spec_label(name: &str, syntax: Syntax) -> String {
    match syntax {
        Syntax::Glsl => format!("@iChannel{name}"),
        Syntax::Lua => format!("@image {name}"),
    }
}

/// ブロックコメントの始まりなら、その終わりの印と、開きの印のバイト数を返す。
fn block_comment_start(t: &str, syntax: Syntax) -> Option<(String, usize)> {
    match syntax {
        Syntax::Glsl => t.starts_with("/*").then(|| ("*/".to_string(), 2)),
        Syntax::Lua => {
            // --[[ ... ]] と --[==[ ... ]==]
            let rest = t.strip_prefix("--[")?;
            let eq = rest.chars().take_while(|&c| c == '=').count();
            rest[eq..]
                .starts_with('[')
                .then(|| (format!("]{}]", "=".repeat(eq)), 4 + eq))
        }
    }
}

/// 行コメントの中身が `@ichannel…` か `@image…` か `@moonshade…`（シェーダーでは `@buffer…`・`@common…`・`@cubemap…` も、
/// Lua では `@keep…` も）で始まっているか、シェーダーで `@lua` なら、その名前。
fn directive_name(comment: &str, syntax: Syntax) -> Option<&str> {
    let rest = comment.trim_start().strip_prefix('@')?;
    let name = rest.split_whitespace().next().unwrap_or("");
    let lower = name.to_ascii_lowercase();
    let known = lower.starts_with("ichannel")
        || lower.starts_with("image")
        || lower.starts_with("moonshade")
        || (syntax == Syntax::Lua && lower.starts_with("keep"))
        || (syntax == Syntax::Glsl
            && (lower.starts_with("buffer")
                || lower.starts_with("common")
                || lower.starts_with("cubemap")
                // `@luminance` のようなただのコメントを指定とみなさないように、全体が同じときだけ。
                || lower == LUA));
    known.then_some(name)
}

/// `bufferA`〜`bufferD` ならバッファーの添字。`BufferA` のような書き間違いはエラーにする
/// （画像のファイルの名前として探して、分かりにくいエラーになるのを避ける）。
fn buffer_index(token: &str) -> Result<Option<usize>, String> {
    if let Some(i) = BUFFER_NAMES.iter().position(|n| *n == token) {
        return Ok(Some(i));
    }
    let lower = token.to_ascii_lowercase();
    if let Some(i) = BUFFER_NAMES
        .iter()
        .position(|n| n.to_ascii_lowercase() == lower)
    {
        return Err(format!(
            "unknown buffer {token:?} (write {}; use ./{token} for a file)",
            BUFFER_NAMES[i]
        ));
    }
    Ok(None)
}

/// `noise3d-grey`・`noise3d-rgba` ならノイズ。大文字・小文字の違いや、`noise3d-gray` のような
/// `noise3d` で始まる書き間違いはエラーにする（バッファーの名前と同じ理由）。
fn noise_name(token: &str) -> Result<Option<Noise>, String> {
    if let Some((_, n)) = NOISE_NAMES.iter().find(|(name, _)| *name == token) {
        return Ok(Some(*n));
    }
    if token.to_ascii_lowercase().starts_with("noise3d") {
        return Err(format!(
            "unknown noise {token:?} (write noise3d-grey or noise3d-rgba; use ./{token} for a file)"
        ));
    }
    Ok(None)
}

/// `cubemapA` なら true。`CubemapA`・`cubemapB` のような書き間違いはエラーにする
/// （バッファーの名前と同じ理由）。
fn is_cubemap(token: &str) -> Result<bool, String> {
    if token == CUBEMAP_NAME {
        return Ok(true);
    }
    let lower = token.to_ascii_lowercase();
    if let Some(rest) = lower.strip_prefix("cubemap")
        && rest.len() <= 1
        && rest.chars().all(|c| c.is_ascii_alphabetic())
    {
        return Err(format!(
            "unknown cubemap {token:?} (write {CUBEMAP_NAME}; use ./{token} for a file)"
        ));
    }
    Ok(false)
}

/// どのファイルを指す指定か。
enum DeclTarget {
    Buffer(usize),
    Common,
    Cubemap,
    Lua,
}

/// `@bufferA a.glsl`・`@common common.glsl`・`@cubemapA cube.glsl`・`@lua petals.lua` を読む。
fn file_decl(name: &str, args: Vec<String>, line: usize) -> Result<Item, String> {
    let err = |msg: String| format!("{line}: {msg}");
    let target = if name == "common" {
        DeclTarget::Common
    } else if name == CUBEMAP_NAME {
        DeclTarget::Cubemap
    } else if name == LUA {
        DeclTarget::Lua
    } else if name.eq_ignore_ascii_case(LUA) {
        return Err(err(format!("unknown directive @{name} (use @{LUA})")));
    } else if name.to_ascii_lowercase().starts_with("cubemap") {
        return Err(err(format!(
            "unknown directive @{name} (use @{CUBEMAP_NAME})"
        )));
    } else {
        match name.strip_prefix("buffer") {
            Some(n @ ("A" | "B" | "C" | "D")) => {
                DeclTarget::Buffer((n.as_bytes()[0] - b'A') as usize)
            }
            _ if name.to_ascii_lowercase().starts_with("buffer") => {
                return Err(err(format!(
                    "unknown directive @{name} (use @bufferA to @bufferD)"
                )));
            }
            _ => return Err(err(format!("unknown directive @{name} (use @common)"))),
        }
    };
    let mut args = args.into_iter();
    let path = args
        .next()
        .ok_or_else(|| err(format!("@{name}: expected a path")))?;
    let decl = FileDecl { path, line };
    if let DeclTarget::Buffer(i) = target {
        let options = buffer_options(args).map_err(|e| err(format!("@{name}: {e}")))?;
        return Ok(Item::Buffer(i, decl, options));
    }
    if let Some(extra) = args.next() {
        return Err(err(format!("@{name}: unexpected argument {extra:?}")));
    }
    Ok(match target {
        DeclTarget::Buffer(_) => unreachable!("handled above"),
        DeclTarget::Common => Item::Common(decl),
        DeclTarget::Cubemap => Item::Cubemap(decl),
        DeclTarget::Lua => Item::Lua(decl),
    })
}

/// バッファーの宣言の、パスの後ろの `key=value` を読む（#177）。
fn buffer_options(args: impl Iterator<Item = String>) -> Result<BufferOptions, String> {
    let mut options = BufferOptions::default();
    for opt in args {
        let (key, value) = split_option(&opt)?;
        match key {
            "format" => {
                options.format = match value {
                    "rgba32f" => BufferFormat::Rgba32f,
                    "rgba16f" => BufferFormat::Rgba16f,
                    _ => {
                        return Err(format!(
                            "{} (use rgba32f or rgba16f)",
                            unknown_value(key, value)
                        ));
                    }
                }
            }
            "scale" => {
                options.scale = value
                    .parse()
                    .ok()
                    .filter(|v| BUFFER_SCALE.contains(v))
                    .ok_or_else(|| {
                        format!(
                            "scale must be a number from {} to {}, got {value:?}",
                            BUFFER_SCALE.start(),
                            BUFFER_SCALE.end()
                        )
                    })?;
            }
            _ => return Err(format!("unknown option {key:?}")),
        }
    }
    Ok(options)
}

/// 行コメント 1 行を読む。指定でなければ None。
fn directive(comment: &str, syntax: Syntax, line: usize) -> Result<Option<Item>, String> {
    let Some(name) = directive_name(comment, syntax) else {
        return Ok(None);
    };
    let err = |msg: String| format!("{line}: {msg}");
    let args = tokenize(comment.trim_start()[1 + name.len()..].trim()).map_err(err)?;
    let lower = name.to_ascii_lowercase();
    if lower.starts_with("buffer")
        || lower.starts_with("common")
        || lower.starts_with("cubemap")
        || lower == LUA
    {
        return file_decl(name, args, line).map(Some);
    }
    if lower.starts_with("moonshade") {
        return moonshade_decl(name, &args)
            .map(|version| Some(Item::Moonshade(VersionDecl { version, line })))
            .map_err(err);
    }
    if syntax == Syntax::Lua && lower.starts_with("keep") {
        return keep_decl(name, &args)
            .map(|()| Some(Item::Keep(line)))
            .map_err(err);
    }
    let mut args = args.into_iter();
    let spec_name = spec_name(name, syntax, &mut args).map_err(err)?;
    let label = spec_label(&spec_name, syntax);
    let err = |msg: String| format!("{line}: {label}: {msg}");
    let path = args.next().ok_or_else(|| err("expected a path".into()))?;
    let target = channel_target(&path, syntax).map_err(err)?;
    // シェーダーの spec_name は "0"〜"3" なので、そのままチャンネルの番号になる。
    let channel = spec_name.parse().unwrap_or(0);
    Ok(Some(match target {
        Target::CubemapPass => cubemap_ref(&label, channel, args, line)?,
        Target::Keyboard => {
            no_options(&path, args).map_err(err)?;
            Item::KeyboardRef(KeyboardRef { channel, line })
        }
        Target::Audio => {
            no_options(&path, args).map_err(err)?;
            Item::AudioRef(AudioRef { channel, line })
        }
        Target::Buffer(buffer) => {
            let (sampler, _) = sampler_options(target, syntax, args).map_err(err)?;
            Item::BufferRef(BufferRef {
                channel,
                buffer,
                sampler,
                line,
            })
        }
        Target::Lua => {
            let (sampler, _) = sampler_options(target, syntax, args).map_err(err)?;
            Item::LuaRef(LuaRef {
                channel,
                sampler,
                line,
            })
        }
        Target::Noise(noise) => {
            let (sampler, _) = sampler_options(target, syntax, args).map_err(err)?;
            Item::NoiseRef(NoiseRef {
                channel,
                noise,
                sampler,
                line,
            })
        }
        Target::Image => {
            let (sampler, cubemap) = sampler_options(target, syntax, args).map_err(err)?;
            Item::Image(ImageSpec {
                name: spec_name,
                path,
                sampler,
                cubemap,
                line,
            })
        }
    }))
}

/// `keyboard`・`audio` には、オプションを書けない。
fn no_options(path: &str, mut args: impl Iterator<Item = String>) -> Result<(), String> {
    match args.next() {
        Some(opt) => Err(format!("{path} takes no options, got {opt:?}")),
        None => Ok(()),
    }
}

/// `@moonshade` を確かめる。引数は版 1 つ（`1` か `1.2`）。
fn moonshade_decl(name: &str, args: &[String]) -> Result<Version, String> {
    if name != "moonshade" {
        return Err(format!("unknown directive @{name} (use @moonshade)"));
    }
    let [arg, rest @ ..] = args else {
        return Err("@moonshade: expected a version (e.g. @moonshade 1)".into());
    };
    if let Some(extra) = rest.first() {
        return Err(format!("@moonshade: unexpected argument {extra:?}"));
    }
    Version::parse(arg).ok_or_else(|| {
        format!("@moonshade: invalid version {arg:?} (write MAJOR or MAJOR.MINOR, e.g. 1 or 1.2)")
    })
}

/// Lua の `@keep` を確かめる。引数は書けない。
fn keep_decl(name: &str, args: &[String]) -> Result<(), String> {
    if name != "keep" {
        return Err(format!("unknown directive @{name} (use @keep)"));
    }
    if let Some(extra) = args.first() {
        return Err(format!("@keep: unexpected argument {extra:?}"));
    }
    Ok(())
}

/// シェーダーはチャンネルの番号（"0"〜"3"）、Lua は `@image` の後ろに書いた画像の名前。
fn spec_name(
    name: &str,
    syntax: Syntax,
    args: &mut impl Iterator<Item = String>,
) -> Result<String, String> {
    match syntax {
        Syntax::Glsl => match name.strip_prefix("iChannel") {
            Some(n @ ("0" | "1" | "2" | "3")) => Ok(n.to_string()),
            _ => Err(format!(
                "unknown directive @{name} (use @iChannel0 to @iChannel3)"
            )),
        },
        Syntax::Lua => {
            if name != "image" {
                return Err(format!("unknown directive @{name} (use @image)"));
            }
            args.next()
                .ok_or_else(|| "@image: expected a name and a path".into())
        }
    }
}

/// `@iChannelN`・`@image` の参照先。
#[derive(Clone, Copy)]
enum Target {
    Buffer(usize),
    Noise(Noise),
    /// `cubemapA`（#72）。
    CubemapPass,
    Keyboard,
    Audio,
    /// `lua`（#174）。
    Lua,
    /// 画像のファイル。
    Image,
}

/// パスから参照先を決める。Lua の壁紙では、どれも画像のファイルの名前として読む。
fn channel_target(path: &str, syntax: Syntax) -> Result<Target, String> {
    if syntax == Syntax::Lua {
        return Ok(Target::Image);
    }
    if let Some(i) = buffer_index(path)? {
        return Ok(Target::Buffer(i));
    }
    if let Some(n) = noise_name(path)? {
        return Ok(Target::Noise(n));
    }
    if is_cubemap(path)? {
        return Ok(Target::CubemapPass);
    }
    for (name, target) in [
        (KEYBOARD, Target::Keyboard),
        (AUDIO, Target::Audio),
        (LUA, Target::Lua),
    ] {
        if path == name {
            return Ok(target);
        }
        // `Keyboard` のような書き間違いは、画像のファイルとして探さずにエラーにする。
        if path.eq_ignore_ascii_case(name) {
            return Err(format!(
                "unknown channel {path:?} (write {name}; use ./{path} for a file)"
            ));
        }
    }
    Ok(Target::Image)
}

/// 参照先ごとの読み方の既定値。
fn default_sampler(target: Target, syntax: Syntax) -> Sampler {
    match target {
        // Shadertoy でバッファーを選んだときの既定（#57）。Lua の絵も同じにする（#174）。
        Target::Buffer(_) | Target::Lua => Sampler {
            filter: Filter::Linear,
            wrap: Wrap::Clamp,
            vflip: false,
        },
        // ノイズの既定は mipmap・repeat（#70）。
        Target::Noise(_) => Sampler {
            vflip: false,
            ..Sampler::default()
        },
        // Lua の画像は 1 枚の絵として置くことが多いので、拡大したときに反対側の端が縁に混ざらないよう
        // clamp を既定にする（#36）。
        _ => Sampler {
            wrap: match syntax {
                Syntax::Glsl => Wrap::Repeat,
                Syntax::Lua => Wrap::Clamp,
            },
            vflip: syntax == Syntax::Glsl,
            ..Sampler::default()
        },
    }
}

/// バッファー・Lua の絵・ノイズ・画像の `key=value` のオプションを読む。読み方と、`type=cubemap` かを返す。
fn sampler_options(
    target: Target,
    syntax: Syntax,
    args: impl Iterator<Item = String>,
) -> Result<(Sampler, bool), String> {
    // vflip と type を書けない参照先の、エラーに書く名前。
    let no_image_options = match target {
        Target::Buffer(_) => Some("a buffer"),
        Target::Noise(_) => Some("noise"),
        Target::Lua => Some(LUA),
        _ => None,
    };
    let mut sampler = default_sampler(target, syntax);
    let mut cubemap = false;
    // キューブマップでは wrap と vflip を書けない。オプションの順番を問わないように、最後に確かめる。
    let mut wrote_wrap = false;
    let mut wrote_vflip = false;
    for opt in args {
        let (key, value) = split_option(&opt)?;
        let bad = || unknown_value(key, value);
        match key {
            "filter" => sampler.filter = filter_value(value).ok_or_else(bad)?,
            "wrap" => {
                wrote_wrap = true;
                sampler.wrap = match value {
                    "clamp" => Wrap::Clamp,
                    "repeat" => Wrap::Repeat,
                    _ => return Err(bad()),
                }
            }
            "vflip" | "type" if let Some(what) = no_image_options => {
                return Err(format!("{key} cannot be used with {what}"));
            }
            "vflip" if syntax == Syntax::Glsl => {
                wrote_vflip = true;
                sampler.vflip = match value {
                    "true" => true,
                    "false" => false,
                    _ => return Err(bad()),
                }
            }
            "type" if syntax == Syntax::Glsl => {
                cubemap = match value {
                    "cubemap" => true,
                    _ => return Err(bad()),
                }
            }
            _ => return Err(format!("unknown option {key:?}")),
        }
    }
    if cubemap {
        // 面の境目は常につながる（GLES 3.0）ので wrap は描画に影響しない。vflip は Shadertoy の
        // キューブマップにない。どちらも、書いたら値によらずエラーにする（#68）。
        if wrote_wrap {
            return Err("wrap cannot be used with a cubemap".into());
        }
        if wrote_vflip {
            return Err("vflip cannot be used with a cubemap".into());
        }
        // 画像の上を +Y にする向きは、変換のシェーダーで決める。デコードした画像は反転しない。
        sampler.wrap = Wrap::Clamp;
        sampler.vflip = false;
    }
    Ok((sampler, cubemap))
}

/// オプションを `key` と `value` に分ける。
fn split_option(opt: &str) -> Result<(&str, &str), String> {
    opt.split_once('=')
        .ok_or_else(|| format!("expected key=value, got {opt:?}"))
}

fn unknown_value(key: &str, value: &str) -> String {
    format!("unknown value {value:?} for {key}")
}

/// `filter=` の値。
fn filter_value(value: &str) -> Option<Filter> {
    match value {
        "nearest" => Some(Filter::Nearest),
        "linear" => Some(Filter::Linear),
        "mipmap" => Some(Filter::Mipmap),
        _ => None,
    }
}

/// `@iChannelN cubemapA` のオプションを読む。書けるのは filter だけで、既定は linear（#72）。
/// wrap は面の境目が常につながるので意味がなく（Shadertoy でも clamp しか選べない）、
/// vflip は Shadertoy のキューブマップにないので、どちらもエラーにする（#68 の画像のキューブマップと同じ）。
fn cubemap_ref(
    label: &str,
    channel: usize,
    args: impl Iterator<Item = String>,
    line: usize,
) -> Result<Item, String> {
    let err = |msg: String| format!("{line}: {label}: {msg}");
    let mut sampler = Sampler {
        filter: Filter::Linear,
        wrap: Wrap::Clamp,
        vflip: false,
    };
    for opt in args {
        let (key, value) = split_option(&opt).map_err(err)?;
        match key {
            "filter" => {
                sampler.filter =
                    filter_value(value).ok_or_else(|| err(unknown_value(key, value)))?
            }
            "wrap" | "vflip" | "type" => {
                return Err(err(format!("{key} cannot be used with {CUBEMAP_NAME}")));
            }
            _ => return Err(err(format!("unknown option {key:?}"))),
        }
    }
    Ok(Item::CubemapRef(CubemapRef {
        channel,
        sampler,
        line,
    }))
}

/// 空白で区切る。`"` で囲んだところは空白を含めて 1 つにする。
fn tokenize(s: &str) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    let mut chars = s.chars().peekable();
    while let Some(&c) = chars.peek() {
        if c.is_whitespace() {
            chars.next();
            continue;
        }
        let mut tok = String::new();
        if c == '"' {
            chars.next();
            loop {
                match chars.next() {
                    Some('"') => break,
                    Some(c) => tok.push(c),
                    None => return Err("unterminated \"".into()),
                }
            }
        } else {
            while let Some(&c) = chars.peek() {
                if c.is_whitespace() {
                    break;
                }
                tok.push(c);
                chars.next();
            }
        }
        out.push(tok);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn glsl(src: &str) -> Result<Vec<ImageSpec>, String> {
        parse_glsl(src).map(|h| h.images)
    }

    fn lua(src: &str) -> Result<Vec<ImageSpec>, String> {
        parse(src, Syntax::Lua).map(|h| h.images)
    }

    #[test]
    fn reads_moonshade_version() {
        let v = |major, minor| Version { major, minor };
        let lua = |src: &str| parse_for(src, Syntax::Lua, "1.2.3").map(|h| h.moonshade);
        let glsl = |src: &str| parse_glsl_for(src, "1.2.3").map(|h| h.moonshade);
        let decl = |version, line| Some(VersionDecl { version, line });
        assert_eq!(lua("function draw() end\n"), Ok(None), "書かなければ None");
        assert_eq!(glsl("void mainImage() {}\n"), Ok(None));
        assert_eq!(lua("-- @moonshade 1\n"), Ok(decl(v(1, 0), 1)));
        assert_eq!(glsl("// title\n// @moonshade 1.2\n"), Ok(decl(v(1, 2), 2)));
        assert_eq!(
            lua("-- @keep\n-- @image a a.png\n--  @moonshade 1\n"),
            Ok(decl(v(1, 0), 3)),
            "ほかの指定と並べてよい"
        );
        assert_eq!(glsl("// @moonshade 0\n"), Ok(decl(v(0, 0), 1)));
    }

    #[test]
    fn rejects_malformed_moonshade() {
        let lua = |src: &str| parse_for(src, Syntax::Lua, "1.2.3").map(|_| ());
        let glsl = |src: &str| parse_glsl_for(src, "1.2.3").map(|_| ());
        let invalid = |line: usize, arg: &str| {
            Err(format!(
                "{line}: @moonshade: invalid version {arg:?} (write MAJOR or MAJOR.MINOR, e.g. 1 or 1.2)"
            ))
        };
        for arg in [
            "1.2.3",
            "one",
            "1.",
            ".2",
            "v1",
            "-1",
            "+1",
            "1.x",
            "99999999999",
        ] {
            assert_eq!(
                lua(&format!("-- @moonshade {arg}\n")),
                invalid(1, arg),
                "{arg}"
            );
            assert_eq!(
                glsl(&format!("// @moonshade {arg}\n")),
                invalid(1, arg),
                "{arg}"
            );
        }
        assert_eq!(
            lua("-- @moonshade\n"),
            Err("1: @moonshade: expected a version (e.g. @moonshade 1)".into())
        );
        assert_eq!(
            glsl("// @moonshade 1 2\n"),
            Err("1: @moonshade: unexpected argument \"2\"".into())
        );
        assert_eq!(
            lua("-- @moonshade 1\n-- @moonshade 1\n"),
            Err("2: @moonshade is specified twice".into()),
            "同じ版でも 2 回はエラー"
        );
        assert_eq!(
            glsl("// @moonshade 1\n// @moonshade 1.1\n"),
            Err("2: @moonshade is specified twice".into())
        );
        assert_eq!(
            lua("-- @Moonshade 1\n"),
            Err("1: unknown directive @Moonshade (use @moonshade)".into())
        );
        assert_eq!(
            glsl("// @moonshadeX 1\n"),
            Err("1: unknown directive @moonshadeX (use @moonshade)".into())
        );
        assert_eq!(
            lua("function draw() end\n-- @moonshade 1\n"),
            Err("2: @moonshade must be in the comments at the top of the file".into())
        );
    }

    #[test]
    fn rejects_moonshade_newer_than_package() {
        let lua = |src: &str, pkg: &str| parse_for(src, Syntax::Lua, pkg).map(|_| ());
        let glsl = |src: &str, pkg: &str| parse_glsl_for(src, pkg).map(|_| ());
        for pkg in ["1.0.0", "1.2.0", "1.2.9", "1.10.0", "2.0.0"] {
            assert_eq!(lua("-- @moonshade 1\n", pkg), Ok(()), "{pkg}");
            assert_eq!(glsl("// @moonshade 1\n", pkg), Ok(()), "{pkg}");
        }
        assert_eq!(glsl("// @moonshade 1.2\n", "1.2.0"), Ok(()));
        assert_eq!(
            lua("-- @moonshade 1.3\n", "1.2.9"),
            Err(
                "1: @moonshade: this wallpaper needs moonshade 1.3 or later (this is 1.2.9)".into()
            ),
            "マイナーバージョンだけが新しくてもエラー"
        );
        assert_eq!(
            glsl("\n// @moonshade 2\n", "1.9.0"),
            Err(
                "2: @moonshade: this wallpaper needs moonshade 2.0 or later (this is 1.9.0)".into()
            )
        );
        assert_eq!(
            lua("-- @moonshade 1\n", "0.3.0"),
            Err(
                "1: @moonshade: this wallpaper needs moonshade 1.0 or later (this is 0.3.0)".into()
            ),
            "0.x の本体では 1 もエラー（#165 の案 a）"
        );
        assert_eq!(
            lua("function draw() end\n", "0.3.0"),
            Ok(()),
            "書かなければ版を比べない"
        );
        assert_eq!(
            parse("-- @moonshade 999\n", Syntax::Lua).map(|_| ()),
            Err(format!(
                "1: @moonshade: this wallpaper needs moonshade 999.0 or later (this is {})",
                env!("CARGO_PKG_VERSION")
            )),
            "parse はこの本体の版と比べる"
        );
    }

    #[test]
    fn reads_keep_only_in_lua() {
        let keep = |src: &str| parse(src, Syntax::Lua).map(|h| h.keep);
        assert_eq!(keep("function draw() end\n"), Ok(false));
        assert_eq!(keep("-- @keep\nfunction draw() end\n"), Ok(true));
        assert_eq!(
            keep("-- title\n-- @image a a.png\n--   @keep\n"),
            Ok(true),
            "@image と並べて、前に空白があってもよい"
        );
        assert_eq!(
            keep("-- @keep\n-- @keep\n"),
            Err("2: @keep is specified twice".into())
        );
        assert_eq!(
            keep("-- @keep true\n"),
            Err("1: @keep: unexpected argument \"true\"".into())
        );
        assert_eq!(
            keep("-- @Keep\n"),
            Err("1: unknown directive @Keep (use @keep)".into())
        );
        assert_eq!(
            keep("-- @keepframe\n"),
            Err("1: unknown directive @keepframe (use @keep)".into())
        );
        assert_eq!(
            keep("function draw() end\n-- @keep\n"),
            Err("2: @keep must be in the comments at the top of the file".into())
        );
        // シェーダーの壁紙では、ただのコメント。
        assert_eq!(parse_glsl("// @keep\n").map(|h| h.images.len()), Ok(0));
    }

    #[test]
    fn reads_channels_with_defaults_and_options() {
        let s = glsl(
            "// @iChannel0 photo.jpg\n\
             // @iChannel2 \"my noise.png\" filter=nearest wrap=clamp vflip=false\n\
             void mainImage(out vec4 c, in vec2 p) {}\n",
        )
        .unwrap();
        assert_eq!(s.len(), 2);
        assert_eq!(s[0].name, "0");
        assert_eq!(s[0].path, "photo.jpg");
        assert_eq!(s[0].sampler, Sampler::default());
        assert_eq!(s[0].line, 1);
        assert_eq!(s[1].name, "2");
        assert_eq!(s[1].path, "my noise.png");
        assert_eq!(
            s[1].sampler,
            Sampler {
                filter: Filter::Nearest,
                wrap: Wrap::Clamp,
                vflip: false
            }
        );
    }

    #[test]
    fn header_may_contain_block_comments_and_blank_lines() {
        let s = glsl(
            "/*\n * MIT License\n */\n\n// The MIT License\n/* one line */\n// @iChannel1 a.png\nvoid mainImage(out vec4 c, in vec2 p) {}\n",
        )
        .unwrap();
        assert_eq!(s[0].name, "1");
        let s = lua("--[[\n license\n]]\n--[==[ x ]==]\n-- @image bg a.png\nfunction draw() end\n")
            .unwrap();
        assert_eq!(s[0].name, "bg");
    }

    #[test]
    fn directive_after_the_header_is_an_error() {
        let e = glsl("void f() {}\n// @iChannel0 a.png\n").unwrap_err();
        assert!(
            e.starts_with("2: @iChannel0 must be in the comments at the top"),
            "{e}"
        );
        // 同じ行でブロックコメントの後ろにコードがあれば、そこで先頭のコメントは終わる。
        let e = glsl("/* x */ float a;\n// @iChannel0 a.png\n").unwrap_err();
        assert!(e.starts_with("2:"), "{e}");
        let e = lua("local x = 1\n-- @image bg a.png\n").unwrap_err();
        assert!(e.starts_with("2: @image must be"), "{e}");
        // 普通のコメントは、後ろにあってもよい。
        glsl("void f() {}\n// @author someone\n// see iChannel0\n").unwrap();
    }

    #[test]
    fn block_comments_closed_on_the_same_line() {
        // 閉じた後ろにコードがあれば、そこで先頭のコメントは終わる。
        let e = lua("--[==[ x ]==] local a = 1\n-- @image bg a.png\n").unwrap_err();
        assert!(e.starts_with("2: @image must be"), "{e}");
        // 閉じた後ろの行コメントに書いた指定は、行の頭に書いていないのでエラーにする（#148）。
        let e = lua("--[[ x ]] -- @image bg a.png\n").unwrap_err();
        assert_eq!(e, "1: @image must be at the start of a line");
        let e = lua("--[[ x ]] -- @keep\n").unwrap_err();
        assert_eq!(e, "1: @keep must be at the start of a line");
        let e = glsl("// x\n/* x */ // @iChannel0 a.png\n").unwrap_err();
        assert_eq!(e, "2: @iChannel0 must be at the start of a line");
        // 開きと違う数の `=` の閉じは、終わりの印ではない。
        let s = lua("--[==[ a ]] b ]=] c ]==]\n-- @image bg a.png\n").unwrap();
        assert_eq!(s[0].name, "bg");
        let s = lua("--[[]]\n-- @image bg a.png\n").unwrap();
        assert_eq!(s[0].name, "bg");
        // 開きの `/*` の `*` を、閉じの `*/` に数えない。
        let s = glsl("/*/ x\n// @iChannel0 a.png\n*/\n// @iChannel1 b.png\n").unwrap();
        assert_eq!(s.len(), 1);
        assert_eq!(s[0].name, "1");
    }

    #[test]
    fn block_comments_closed_on_a_later_line() {
        // 閉じた行の後ろにコードがあれば、そこで先頭のコメントは終わる。
        let e = glsl("/*\n x\n*/ float a;\n// @iChannel0 a.png\n").unwrap_err();
        assert!(
            e.starts_with("4: @iChannel0 must be in the comments at the top"),
            "{e}"
        );
        let e = lua("--[[\n x\n]] local a = 1\n-- @image bg a.png\n").unwrap_err();
        assert!(e.starts_with("4: @image must be"), "{e}");
        // 閉じた行の後ろの行コメントに書いた指定は、行の頭に書いていないのでエラーにする（#148）。
        let e = glsl("/*\n x\n*/ // @iChannel0 a.png\nvoid f() {}\n").unwrap_err();
        assert_eq!(e, "3: @iChannel0 must be at the start of a line");
        let e = lua("--[==[\n x\n]==] -- @image bg a.png\n").unwrap_err();
        assert_eq!(e, "3: @image must be at the start of a line");
        // 書き間違いの名前も、読む前に同じエラーにする。
        let e = glsl("/*\n x\n*/ // @ichannel0 a.png\n").unwrap_err();
        assert_eq!(e, "3: @ichannel0 must be at the start of a line");
        // 指定でない行コメントなら、エラーにしない。
        assert!(glsl("/*\n x\n*/ // @author me\n").unwrap().is_empty());
        // 閉じないまま終わるブロックコメントの中は、指定として読まない。
        assert!(glsl("/*\n// @iChannel0 a.png\n").unwrap().is_empty());
        assert!(lua("--[[\n-- @image bg a.png\n").unwrap().is_empty());
    }

    #[test]
    fn block_comments_after_the_header_are_not_skipped() {
        // 先頭のコメントより後ろでは、ブロックコメントの中の指定もエラーにする。
        let e = glsl("void f() {}\n/*\n// @iChannel0 a.png\n*/\n").unwrap_err();
        assert!(
            e.starts_with("3: @iChannel0 must be in the comments at the top"),
            "{e}"
        );
        let e = lua("local a = 1\n--[[\n-- @image bg a.png\n]]\n").unwrap_err();
        assert!(e.starts_with("3: @image must be"), "{e}");
    }

    #[test]
    fn other_at_names_are_plain_comments() {
        assert!(glsl("// @author me\n// @license MIT\n").unwrap().is_empty());
        assert!(lua("-- @author me\n").unwrap().is_empty());
    }

    #[test]
    fn misspelled_directives_are_errors() {
        for (src, want) in [
            ("// @iChannel4 a.png", "unknown directive @iChannel4"),
            ("// @ichannel0 a.png", "unknown directive @ichannel0"),
            ("// @iChannel a.png", "unknown directive @iChannel"),
            ("// @image bg a.png", "unknown directive @image"),
        ] {
            let e = glsl(src).unwrap_err();
            assert!(e.contains(want), "{src}: {e}");
        }
        for (src, want) in [
            ("-- @images bg a.png", "unknown directive @images"),
            ("-- @Image bg a.png", "unknown directive @Image"),
            ("-- @iChannel0 a.png", "unknown directive @iChannel0"),
        ] {
            let e = lua(src).unwrap_err();
            assert!(e.contains(want), "{src}: {e}");
        }
    }

    #[test]
    fn bad_arguments_are_errors() {
        for (src, want) in [
            ("// @iChannel0", "@iChannel0: expected a path"),
            (
                "// @iChannel0 a.png filter=cubic",
                "unknown value \"cubic\" for filter",
            ),
            (
                "// @iChannel0 a.png wrap=mirror",
                "unknown value \"mirror\" for wrap",
            ),
            (
                "// @iChannel0 a.png vflip=yes",
                "unknown value \"yes\" for vflip",
            ),
            ("// @iChannel0 a.png size=2", "unknown option \"size\""),
            ("// @iChannel0 a.png nearest", "expected key=value"),
            ("// @iChannel0 \"a.png", "unterminated"),
            (
                "// @iChannel0 a.png\n// @iChannel0 b.png",
                "2: @iChannel0 is specified twice",
            ),
        ] {
            let e = glsl(src).unwrap_err();
            assert!(e.contains(want), "{src}: {e}");
        }
        for (src, want) in [
            ("-- @image", "expected a name and a path"),
            ("-- @image bg", "@image bg: expected a path"),
            // Lua の座標は左上が原点なので、vflip は受け付けない。
            ("-- @image bg a.png vflip=false", "unknown option \"vflip\""),
            (
                "-- @image bg a.png\n-- @image bg b.png",
                "@image bg is specified twice",
            ),
        ] {
            let e = lua(src).unwrap_err();
            assert!(e.contains(want), "{src}: {e}");
        }
    }

    #[test]
    fn reads_buffers_common_and_buffer_channels() {
        let h = parse_glsl(
            "// @bufferA a.glsl\n\
             // @bufferC \"my c.glsl\"\n\
             // @common common.glsl\n\
             // @iChannel0 bufferA\n\
             // @iChannel1 bufferC filter=mipmap wrap=repeat\n\
             // @iChannel2 photo.jpg\n\
             // @iChannel3 ./bufferB\n",
        )
        .unwrap();
        assert_eq!(h.buffers[0].as_ref().unwrap().path, "a.glsl");
        assert!(h.buffers[1].is_none());
        assert_eq!(h.buffers[2].as_ref().unwrap().path, "my c.glsl");
        assert_eq!(h.buffers[2].as_ref().unwrap().line, 2);
        assert_eq!(h.common.as_ref().unwrap().path, "common.glsl");
        assert_eq!(h.first_pass_decl(), Some((1, "@bufferA".to_string())));
        assert_eq!(h.first_channel(), Some((4, 0)));
        assert_eq!(h.buffer_refs.len(), 2);
        // バッファーの既定は Shadertoy と同じ linear・clamp。
        assert_eq!(
            h.buffer_refs[0],
            BufferRef {
                channel: 0,
                buffer: 0,
                sampler: Sampler {
                    filter: Filter::Linear,
                    wrap: Wrap::Clamp,
                    vflip: false
                },
                line: 4
            }
        );
        assert_eq!(h.buffer_refs[1].buffer, 2);
        assert_eq!(h.buffer_refs[1].sampler.filter, Filter::Mipmap);
        assert_eq!(h.buffer_refs[1].sampler.wrap, Wrap::Repeat);
        // 画像は今までどおり。./bufferB はファイルの名前。
        assert_eq!(h.images.len(), 2);
        assert_eq!(h.images[0].name, "2");
        assert_eq!(h.images[1].path, "./bufferB");
    }

    #[test]
    fn bad_buffer_directives_are_errors() {
        for (src, want) in [
            (
                "// @bufferE a.glsl",
                "unknown directive @bufferE (use @bufferA to @bufferD)",
            ),
            ("// @buffera a.glsl", "unknown directive @buffera"),
            ("// @BufferA a.glsl", "unknown directive @BufferA"),
            (
                "// @Common c.glsl",
                "unknown directive @Common (use @common)",
            ),
            ("// @bufferA", "@bufferA: expected a path"),
            ("// @common", "@common: expected a path"),
            (
                "// @bufferA a.glsl filter=linear",
                "@bufferA: unknown option \"filter\"",
            ),
            (
                "// @bufferA a.glsl\n// @bufferA b.glsl",
                "2: @bufferA is specified twice",
            ),
            (
                "// @common a.glsl\n// @common b.glsl",
                "2: @common is specified twice",
            ),
            (
                "// @iChannel0 bufferA vflip=false",
                "@iChannel0: vflip cannot be used with a buffer",
            ),
            (
                "// @iChannel0 BufferA",
                "@iChannel0: unknown buffer \"BufferA\" (write bufferA; use ./BufferA for a file)",
            ),
            (
                "// @iChannel1 bufferA\n// @iChannel1 a.png",
                "2: @iChannel1 is specified twice",
            ),
            (
                "// @iChannel0 bufferA filter=cubic",
                "unknown value \"cubic\" for filter",
            ),
            (
                "void f() {}\n// @bufferA a.glsl",
                "2: @bufferA must be in the comments at the top",
            ),
        ] {
            let e = parse_glsl(src).unwrap_err();
            assert!(e.contains(want), "{src}: {e}");
        }
        // Lua の壁紙では @buffer・@common はただのコメント。
        assert!(
            lua("-- @bufferA a.glsl\n-- @common c.glsl\n")
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn reads_keyboard_channels() {
        let h = parse_glsl("// @iChannel0 photo.png\n// @iChannel3 keyboard\n").unwrap();
        assert_eq!(
            h.keyboard_refs,
            [KeyboardRef {
                channel: 3,
                line: 2
            }]
        );
        assert_eq!(h.images.len(), 1);
        assert_eq!(h.first_channel(), Some((1, 0)));
        let h = parse_glsl("// @iChannel1 keyboard\n").unwrap();
        assert_eq!(h.first_channel(), Some((1, 1)));
        // ./keyboard は画像のファイル。
        let h = parse_glsl("// @iChannel0 ./keyboard\n").unwrap();
        assert!(h.keyboard_refs.is_empty());
        assert_eq!(h.images[0].path, "./keyboard");
        for (src, want) in [
            (
                "// @iChannel0 keyboard filter=nearest",
                "1: @iChannel0: keyboard takes no options, got \"filter=nearest\"",
            ),
            (
                "// @iChannel0 Keyboard",
                "1: @iChannel0: unknown channel \"Keyboard\" (write keyboard; use ./Keyboard for a file)",
            ),
            (
                "// @iChannel0 keyboard\n// @iChannel0 a.png",
                "2: @iChannel0 is specified twice",
            ),
            (
                "void f() {}\n// @iChannel0 keyboard",
                "2: @iChannel0 must be in the comments at the top",
            ),
        ] {
            let e = parse_glsl(src).unwrap_err();
            assert!(e.starts_with(want), "{src:?}: {e}");
        }
        // Lua の @image に keyboard と書いたら、keyboard という名前の画像のファイル。
        let specs = lua("-- @image k keyboard\n").unwrap();
        assert_eq!(specs[0].path, "keyboard");
    }

    #[test]
    fn reads_audio_channels() {
        let h = parse_glsl("// @iChannel0 photo.png\n// @iChannel2 audio\n").unwrap();
        assert_eq!(
            h.audio_refs,
            [AudioRef {
                channel: 2,
                line: 2
            }]
        );
        assert!(h.keyboard_refs.is_empty());
        assert_eq!(h.images.len(), 1);
        let h = parse_glsl("// @iChannel3 audio\n").unwrap();
        assert_eq!(h.first_channel(), Some((1, 3)));
        // ./audio は画像のファイル。
        let h = parse_glsl("// @iChannel0 ./audio\n").unwrap();
        assert!(h.audio_refs.is_empty());
        assert_eq!(h.images[0].path, "./audio");
        for (src, want) in [
            (
                "// @iChannel0 audio filter=nearest",
                "1: @iChannel0: audio takes no options, got \"filter=nearest\"",
            ),
            (
                "// @iChannel0 Audio",
                "1: @iChannel0: unknown channel \"Audio\" (write audio; use ./Audio for a file)",
            ),
            (
                "// @iChannel0 audio\n// @iChannel0 keyboard",
                "2: @iChannel0 is specified twice",
            ),
            (
                "void f() {}\n// @iChannel0 audio",
                "2: @iChannel0 must be in the comments at the top",
            ),
        ] {
            let e = parse_glsl(src).unwrap_err();
            assert!(e.starts_with(want), "{src:?}: {e}");
        }
        // Lua の @image に audio と書いたら、audio という名前の画像のファイル。
        let specs = lua("-- @image a audio\n").unwrap();
        assert_eq!(specs[0].path, "audio");
    }

    #[test]
    fn reads_noise_channels() {
        let h = parse_glsl(
            "// @iChannel0 noise3d-grey\n\
             // @iChannel1 noise3d-rgba filter=nearest wrap=clamp\n\
             // @iChannel2 ./noise3d-rgba\n",
        )
        .unwrap();
        assert_eq!(
            h.noise_refs,
            vec![
                NoiseRef {
                    channel: 0,
                    noise: Noise::Grey,
                    sampler: Sampler {
                        filter: Filter::Mipmap,
                        wrap: Wrap::Repeat,
                        vflip: false
                    },
                    line: 1
                },
                NoiseRef {
                    channel: 1,
                    noise: Noise::Rgba,
                    sampler: Sampler {
                        filter: Filter::Nearest,
                        wrap: Wrap::Clamp,
                        vflip: false
                    },
                    line: 2
                },
            ]
        );
        assert_eq!(h.first_channel(), Some((1, 0)));
        // ./noise3d-rgba はファイルの名前。
        assert_eq!(h.images.len(), 1);
        assert_eq!(h.images[0].path, "./noise3d-rgba");
        // Lua の壁紙では、ただのファイルの名前。
        assert_eq!(
            lua("-- @image n noise3d-rgba\n").unwrap()[0].path,
            "noise3d-rgba"
        );
    }

    #[test]
    fn bad_noise_directives_are_errors() {
        for (src, want) in [
            (
                "// @iChannel0 noise3d-gray",
                "@iChannel0: unknown noise \"noise3d-gray\" (write noise3d-grey or noise3d-rgba; use ./noise3d-gray for a file)",
            ),
            (
                "// @iChannel0 Noise3D-rgba",
                "unknown noise \"Noise3D-rgba\"",
            ),
            ("// @iChannel0 noise3d", "unknown noise \"noise3d\""),
            (
                "// @iChannel0 noise3d-rgba vflip=false",
                "@iChannel0: vflip cannot be used with noise",
            ),
            (
                "// @iChannel0 noise3d-rgba filter=cubic",
                "unknown value \"cubic\" for filter",
            ),
            (
                "// @iChannel1 noise3d-grey\n// @iChannel1 a.png",
                "2: @iChannel1 is specified twice",
            ),
        ] {
            let e = parse_glsl(src).unwrap_err();
            assert!(e.contains(want), "{src}: {e}");
        }
    }

    #[test]
    fn reads_cubemap_channels() {
        let s = glsl(
            "// @iChannel0 sky.jpg type=cubemap\n\
             // @iChannel1 b.png filter=nearest type=cubemap\n\
             // @iChannel2 photo.jpg\n",
        )
        .unwrap();
        assert!(s[0].cubemap);
        // 既定は Shadertoy でキューブマップを選んだときと同じ mipmap。画像は反転しない。
        assert_eq!(
            s[0].sampler,
            Sampler {
                filter: Filter::Mipmap,
                wrap: Wrap::Clamp,
                vflip: false
            }
        );
        // type はどの順番でも書ける。
        assert!(s[1].cubemap);
        assert_eq!(s[1].sampler.filter, Filter::Nearest);
        assert!(!s[2].cubemap);
    }

    #[test]
    fn bad_cubemap_directives_are_errors() {
        for (src, want) in [
            (
                "// @iChannel0 sky.jpg type=cubemap wrap=clamp",
                "@iChannel0: wrap cannot be used with a cubemap",
            ),
            // 順番が逆でも、既定と同じ値でもエラー。
            (
                "// @iChannel0 sky.jpg wrap=repeat type=cubemap",
                "@iChannel0: wrap cannot be used with a cubemap",
            ),
            (
                "// @iChannel0 sky.jpg vflip=false type=cubemap",
                "@iChannel0: vflip cannot be used with a cubemap",
            ),
            (
                "// @iChannel0 sky.jpg type=cube",
                "unknown value \"cube\" for type",
            ),
            (
                "// @iChannel0 sky.jpg type=2d",
                "unknown value \"2d\" for type",
            ),
            (
                "// @iChannel0 bufferA type=cubemap",
                "@iChannel0: type cannot be used with a buffer",
            ),
            (
                "// @iChannel0 noise3d-rgba type=cubemap",
                "@iChannel0: type cannot be used with noise",
            ),
        ] {
            let e = parse_glsl(src).unwrap_err();
            assert!(e.contains(want), "{src}: {e}");
        }
        // Lua の壁紙ではキューブマップを扱わない。
        let e = lua("-- @image sky a.jpg type=cubemap").unwrap_err();
        assert!(e.contains("unknown option \"type\""), "{e}");
    }

    #[test]
    fn reads_cubemap_pass_and_its_channels() {
        let h = parse_glsl(
            "// @cubemapA cube.glsl\n\
             // @iChannel0 cubemapA\n\
             // @iChannel2 cubemapA filter=mipmap\n\
             // @iChannel1 ./cubemapA\n\
             // @iChannel3 cubemap.png\n",
        )
        .unwrap();
        assert_eq!(
            h.cubemap,
            Some(FileDecl {
                path: "cube.glsl".into(),
                line: 1
            })
        );
        assert_eq!(h.first_pass_decl(), Some((1, "@cubemapA".into())));
        assert_eq!(h.cubemap_refs.len(), 2);
        assert_eq!(h.cubemap_refs[0].channel, 0);
        // 既定は Shadertoy で Cubemap A を選んだときと同じ linear・clamp（#72）。
        assert_eq!(
            h.cubemap_refs[0].sampler,
            Sampler {
                filter: Filter::Linear,
                wrap: Wrap::Clamp,
                vflip: false
            }
        );
        assert_eq!(h.cubemap_refs[1].channel, 2);
        assert_eq!(h.cubemap_refs[1].sampler.filter, Filter::Mipmap);
        // ./cubemapA と cubemap.png は画像のファイル。
        assert_eq!(h.images[0].path, "./cubemapA");
        assert_eq!(h.images[1].path, "cubemap.png");
        assert_eq!(h.first_channel(), Some((2, 0)));
    }

    #[test]
    fn bad_cubemap_pass_directives_are_errors() {
        for (src, want) in [
            (
                "// @iChannel0 cubemapA wrap=clamp",
                "1: @iChannel0: wrap cannot be used with cubemapA",
            ),
            (
                "// @iChannel0 cubemapA vflip=false",
                "@iChannel0: vflip cannot be used with cubemapA",
            ),
            (
                "// @iChannel0 cubemapA type=cubemap",
                "@iChannel0: type cannot be used with cubemapA",
            ),
            (
                "// @iChannel0 cubemapA filter=cubic",
                "@iChannel0: unknown value \"cubic\" for filter",
            ),
            ("// @iChannel0 cubemapA size=512", "unknown option \"size\""),
            (
                "// @iChannel0 CubemapA",
                "unknown cubemap \"CubemapA\" (write cubemapA; use ./CubemapA for a file)",
            ),
            ("// @iChannel0 cubemapB", "unknown cubemap \"cubemapB\""),
            ("// @iChannel0 cubemap", "unknown cubemap \"cubemap\""),
            (
                "// @iChannel0 cubemapA\n// @iChannel0 bufferA",
                "2: @iChannel0 is specified twice",
            ),
            (
                "// @cubemapB b.glsl",
                "unknown directive @cubemapB (use @cubemapA)",
            ),
            ("// @CubemapA b.glsl", "unknown directive @CubemapA"),
            ("// @cubemapA", "@cubemapA: expected a path"),
            ("// @cubemapA a.glsl b.glsl", "unexpected argument"),
            (
                "// @cubemapA a.glsl\n// @cubemapA b.glsl",
                "2: @cubemapA is specified twice",
            ),
            (
                "void mainImage(out vec4 c, in vec2 p) {}\n// @cubemapA a.glsl",
                "2: @cubemapA must be in the comments at the top of the file",
            ),
        ] {
            let e = parse_glsl(src).unwrap_err();
            assert!(e.contains(want), "{src}: {e}");
        }
        // Lua の壁紙では @cubemapA はただのコメントで、cubemapA は画像のファイルの名前。
        assert_eq!(lua("-- @cubemapA a.glsl").unwrap(), vec![]);
        assert_eq!(lua("-- @image sky cubemapA").unwrap()[0].path, "cubemapA");
    }

    #[test]
    fn lua_images_default_to_mipmap_clamp_without_flip() {
        let s =
            lua("-- @image bg a.png\n-- @image dots b.png filter=nearest wrap=repeat\n").unwrap();
        assert_eq!(
            s[0].sampler,
            Sampler {
                filter: Filter::Mipmap,
                wrap: Wrap::Clamp,
                vflip: false
            }
        );
        assert_eq!(s[1].name, "dots");
        assert_eq!(s[1].sampler.filter, Filter::Nearest);
        assert_eq!(s[1].sampler.wrap, Wrap::Repeat);
    }

    /// 2 行目の指定のエラーを、行番号とラベルを含めた全文で返す。
    fn glsl_err(line: &str) -> String {
        glsl(&format!("// header\n{line}")).unwrap_err()
    }

    fn lua_err(line: &str) -> String {
        lua(&format!("-- header\n{line}")).unwrap_err()
    }

    #[test]
    fn channel_errors_keep_their_full_messages() {
        for (src, want) in [
            (
                "// @iChannel4 a.png",
                "2: unknown directive @iChannel4 (use @iChannel0 to @iChannel3)",
            ),
            ("// @iChannel0", "2: @iChannel0: expected a path"),
            ("// @iChannel0 \"a.png", "2: unterminated \""),
            (
                "// @iChannel1 a.png nearest",
                "2: @iChannel1: expected key=value, got \"nearest\"",
            ),
            (
                "// @iChannel1 a.png filter=cubic",
                "2: @iChannel1: unknown value \"cubic\" for filter",
            ),
            (
                "// @iChannel1 a.png wrap=mirror",
                "2: @iChannel1: unknown value \"mirror\" for wrap",
            ),
            (
                "// @iChannel1 a.png vflip=yes",
                "2: @iChannel1: unknown value \"yes\" for vflip",
            ),
            (
                "// @iChannel1 a.png type=2d",
                "2: @iChannel1: unknown value \"2d\" for type",
            ),
            (
                "// @iChannel1 a.png size=2",
                "2: @iChannel1: unknown option \"size\"",
            ),
            (
                "// @iChannel1 sky.jpg type=cubemap wrap=clamp",
                "2: @iChannel1: wrap cannot be used with a cubemap",
            ),
            (
                "// @iChannel1 sky.jpg vflip=false type=cubemap",
                "2: @iChannel1: vflip cannot be used with a cubemap",
            ),
            (
                "// @iChannel2 BufferA",
                "2: @iChannel2: unknown buffer \"BufferA\" (write bufferA; use ./BufferA for a file)",
            ),
            (
                "// @iChannel2 bufferA vflip=false",
                "2: @iChannel2: vflip cannot be used with a buffer",
            ),
            (
                "// @iChannel2 bufferA type=cubemap",
                "2: @iChannel2: type cannot be used with a buffer",
            ),
            (
                "// @iChannel3 noise3d-gray",
                "2: @iChannel3: unknown noise \"noise3d-gray\" (write noise3d-grey or noise3d-rgba; use ./noise3d-gray for a file)",
            ),
            (
                "// @iChannel3 noise3d-grey vflip=false",
                "2: @iChannel3: vflip cannot be used with noise",
            ),
            (
                "// @iChannel3 noise3d-grey type=cubemap",
                "2: @iChannel3: type cannot be used with noise",
            ),
            (
                "// @iChannel1 Audio",
                "2: @iChannel1: unknown channel \"Audio\" (write audio; use ./Audio for a file)",
            ),
            (
                "// @iChannel1 audio filter=nearest",
                "2: @iChannel1: audio takes no options, got \"filter=nearest\"",
            ),
        ] {
            assert_eq!(glsl_err(src), want, "{src}");
        }
        for (src, want) in [
            (
                "-- @Image bg a.png",
                "2: unknown directive @Image (use @image)",
            ),
            ("-- @image", "2: @image: expected a name and a path"),
            ("-- @image bg", "2: @image bg: expected a path"),
            (
                "-- @image bg a.png nearest",
                "2: @image bg: expected key=value, got \"nearest\"",
            ),
            (
                "-- @image bg a.png filter=cubic",
                "2: @image bg: unknown value \"cubic\" for filter",
            ),
            (
                "-- @image bg a.png vflip=false",
                "2: @image bg: unknown option \"vflip\"",
            ),
            (
                "-- @image bg a.png type=cubemap",
                "2: @image bg: unknown option \"type\"",
            ),
        ] {
            assert_eq!(lua_err(src), want, "{src}");
        }
    }

    #[test]
    fn cubemap_pass_errors_keep_their_full_messages() {
        for (src, want) in [
            (
                "// @iChannel1 CubemapA",
                "2: @iChannel1: unknown cubemap \"CubemapA\" (write cubemapA; use ./CubemapA for a file)",
            ),
            (
                "// @iChannel1 cubemapA nearest",
                "2: @iChannel1: expected key=value, got \"nearest\"",
            ),
            (
                "// @iChannel1 cubemapA filter=cubic",
                "2: @iChannel1: unknown value \"cubic\" for filter",
            ),
            (
                "// @iChannel1 cubemapA wrap=clamp",
                "2: @iChannel1: wrap cannot be used with cubemapA",
            ),
            (
                "// @iChannel1 cubemapA vflip=false",
                "2: @iChannel1: vflip cannot be used with cubemapA",
            ),
            (
                "// @iChannel1 cubemapA type=cubemap",
                "2: @iChannel1: type cannot be used with cubemapA",
            ),
            (
                "// @iChannel1 cubemapA size=512",
                "2: @iChannel1: unknown option \"size\"",
            ),
        ] {
            assert_eq!(glsl_err(src), want, "{src}");
        }
    }

    #[test]
    fn earlier_errors_win() {
        for (src, want) in [
            // 引数を区切る誤りは、指定の名前の誤りより先に出る。
            ("// @iChannel9 \"a", "2: unterminated \""),
            // オプションは書いた順に確かめる。
            (
                "// @iChannel1 a.png filter=cubic size=2",
                "2: @iChannel1: unknown value \"cubic\" for filter",
            ),
            // バッファー・ノイズに書けないオプションは、値より先に確かめる。
            (
                "// @iChannel1 bufferA vflip=yes",
                "2: @iChannel1: vflip cannot be used with a buffer",
            ),
            (
                "// @iChannel1 noise3d-grey type=2d",
                "2: @iChannel1: type cannot be used with noise",
            ),
            // 値の誤りは、キューブマップとの組み合わせより先に出る。
            (
                "// @iChannel1 sky.jpg type=cubemap wrap=mirror",
                "2: @iChannel1: unknown value \"mirror\" for wrap",
            ),
            // キューブマップとの組み合わせは、wrap を vflip より先に確かめる。
            (
                "// @iChannel1 sky.jpg vflip=false wrap=clamp type=cubemap",
                "2: @iChannel1: wrap cannot be used with a cubemap",
            ),
            // cubemapA のオプションの値は、名前より後に確かめる。
            (
                "// @iChannel1 cubemapA wrap=mirror",
                "2: @iChannel1: wrap cannot be used with cubemapA",
            ),
        ] {
            assert_eq!(glsl_err(src), want, "{src}");
        }
    }

    #[test]
    fn channel_numbers_are_kept_for_each_kind() {
        let h = parse_glsl(
            "// @iChannel3 bufferA\n\
             // @iChannel2 noise3d-grey\n\
             // @iChannel1 cubemapA\n\
             // @iChannel0 keyboard\n",
        )
        .unwrap();
        assert_eq!(h.buffer_refs[0].channel, 3);
        assert_eq!(h.noise_refs[0].channel, 2);
        assert_eq!(h.cubemap_refs[0].channel, 1);
        assert_eq!(h.keyboard_refs[0].channel, 0);
    }

    #[test]
    fn reads_buffer_options() {
        let h = parse_glsl(
            "// @bufferA a.glsl\n// @bufferB b.glsl format=rgba16f\n\
             // @bufferC c.glsl scale=0.125\n// @bufferD d.glsl scale=1 format=rgba32f\n",
        )
        .unwrap();
        let o = |format, scale| BufferOptions { format, scale };
        assert_eq!(
            h.buffer_options,
            [
                BufferOptions::default(),
                o(BufferFormat::Rgba16f, 1.0),
                o(BufferFormat::Rgba32f, 0.125),
                o(BufferFormat::Rgba32f, 1.0),
            ]
        );
        assert_eq!(BufferOptions::default(), o(BufferFormat::Rgba32f, 1.0));
    }

    #[test]
    fn bad_buffer_options_are_errors() {
        for (options, want) in [
            (
                "format=rgba8",
                "unknown value \"rgba8\" for format (use rgba32f or rgba16f)",
            ),
            ("format=RGBA16F", "unknown value \"RGBA16F\" for format"),
            (
                "scale=0.1",
                "scale must be a number from 0.125 to 1, got \"0.1\"",
            ),
            (
                "scale=2",
                "scale must be a number from 0.125 to 1, got \"2\"",
            ),
            ("scale=NaN", "scale must be a number"),
            ("scale=1/2", "scale must be a number"),
            ("scale=", "scale must be a number"),
            ("filter=nearest", "unknown option \"filter\""),
            ("b.glsl", "expected key=value, got \"b.glsl\""),
        ] {
            let e = parse_glsl(&format!("\n// @bufferB a.glsl {options}")).unwrap_err();
            assert!(
                e.starts_with(&format!("2: @bufferB: {want}")),
                "{options}: {e}"
            );
        }
        // ほかのファイルの指定には書けない。
        for name in ["common", "cubemapA", "lua"] {
            let e = parse_glsl(&format!("// @{name} a.glsl scale=0.5")).unwrap_err();
            assert_eq!(e, format!("1: @{name}: unexpected argument \"scale=0.5\""));
        }
    }

    #[test]
    fn reads_the_lua_file_and_its_channels() {
        let h = parse_glsl(
            "// @lua \"my petals.lua\"\n// @iChannel0 lua\n// @iChannel2 lua filter=mipmap wrap=repeat\n",
        )
        .unwrap();
        assert_eq!(
            h.lua,
            Some(FileDecl {
                path: "my petals.lua".into(),
                line: 1
            })
        );
        // 既定はバッファーと同じ linear・clamp。
        let lua_ref = |channel, filter, wrap, line| LuaRef {
            channel,
            sampler: Sampler {
                filter,
                wrap,
                vflip: false,
            },
            line,
        };
        assert_eq!(
            h.lua_refs,
            [
                lua_ref(0, Filter::Linear, Wrap::Clamp, 2),
                lua_ref(2, Filter::Mipmap, Wrap::Repeat, 3)
            ]
        );
        assert!(h.images.is_empty());
        assert_eq!(h.first_pass_decl(), Some((1, "@lua".into())));
        assert_eq!(h.first_channel(), Some((2, 0)));
        // ./lua は画像のファイル。`@lua` で始まるだけの別の名前は、ただのコメント。
        let h = parse_glsl("// @luminance 0.5\n// @iChannel0 ./lua\n").unwrap();
        assert!(h.lua.is_none() && h.lua_refs.is_empty());
        assert_eq!(h.images[0].path, "./lua");
        // Lua の壁紙では、@lua はただのコメント、lua は画像のファイルの名前。
        let specs = lua("-- @lua a.lua\n-- @image x lua\n").unwrap();
        assert_eq!(specs.len(), 1);
        assert_eq!(specs[0].path, "lua");
    }

    #[test]
    fn bad_lua_directives_are_errors() {
        for (src, want) in [
            ("// @lua", "1: @lua: expected a path"),
            (
                "// @lua a.lua b.lua",
                "1: @lua: unexpected argument \"b.lua\"",
            ),
            ("// @Lua a.lua", "1: unknown directive @Lua (use @lua)"),
            ("// @lua a.lua\n// @lua b.lua", "2: @lua is specified twice"),
            (
                "// @iChannel0 Lua",
                "1: @iChannel0: unknown channel \"Lua\" (write lua; use ./Lua for a file)",
            ),
            (
                "// @iChannel0 lua vflip=false",
                "1: @iChannel0: vflip cannot be used with lua",
            ),
            (
                "// @iChannel0 lua type=cubemap",
                "1: @iChannel0: type cannot be used with lua",
            ),
            (
                "// @iChannel0 lua\n// @iChannel0 bufferA",
                "2: @iChannel0 is specified twice",
            ),
            (
                "void f() {}\n// @lua a.lua",
                "2: @lua must be in the comments at the top",
            ),
        ] {
            let e = parse_glsl(src).unwrap_err();
            assert!(e.starts_with(want), "{src:?}: {e}");
        }
    }

    #[test]
    fn lua_reads_shader_channel_names_as_files() {
        for path in [
            "bufferA",
            "BufferA",
            "Keyboard",
            "Audio",
            "noise3d-gray",
            "CubemapA",
        ] {
            let s = lua(&format!("-- @image x {path} filter=nearest\n")).unwrap();
            assert_eq!(
                s,
                vec![ImageSpec {
                    name: "x".into(),
                    path: path.into(),
                    sampler: Sampler {
                        filter: Filter::Nearest,
                        wrap: Wrap::Clamp,
                        vflip: false
                    },
                    cubemap: false,
                    line: 1
                }],
                "{path}"
            );
        }
    }

    #[test]
    fn paths_resolve_from_the_wallpaper_directory() {
        let wp = Path::new("/w/walls/a.glsl");
        let home = Some(std::ffi::OsStr::new("/home/u"));
        assert_eq!(
            resolve_path("img/p.png", wp, home),
            Path::new("/w/walls/img/p.png")
        );
        assert_eq!(
            resolve_path("/abs/p.png", wp, home),
            Path::new("/abs/p.png")
        );
        assert_eq!(
            resolve_path("~/Pictures/p.png", wp, home),
            Path::new("/home/u/Pictures/p.png")
        );
        // ~ の後ろが / でなければ、ただの名前として扱う。
        assert_eq!(
            resolve_path("~x.png", wp, home),
            Path::new("/w/walls/~x.png")
        );
        // 壁紙がカレントディレクトリにあるとき。
        assert_eq!(
            resolve_path("p.png", Path::new("a.glsl"), home),
            Path::new("p.png")
        );
    }
}
