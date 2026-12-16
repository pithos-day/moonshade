use std::path::PathBuf;

pub const USAGE: &str = "usage: moonshade [-h] [-v] [-o OUTPUT] [-f FPS] [-s SCALE] [-l background|bottom|top|overlay] [-m MIB] [-p] <wallpaper.lua|wallpaper.glsl|directory|wallpaper.zip>";

/// `--scale` で受け付ける範囲。
pub const SCALE_MIN: f64 = 0.25;
pub const SCALE_MAX: f64 = 2.0;

const MIB: u64 = 1024 * 1024;
/// `--memory` の既定（バイト）。Lua のヒープ（#120）とデコードした画素（#121）の、それぞれの上限。
pub const DEFAULT_MEMORY_LIMIT: u64 = 1024 * MIB;

#[derive(Debug, Clone, PartialEq)]
pub enum OutputSelector {
    All,
    Name(String),
}

impl OutputSelector {
    pub fn matches(&self, name: &str) -> bool {
        match self {
            OutputSelector::All => true,
            OutputSelector::Name(n) => n == name,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum LayerName {
    Background,
    Bottom,
    Top,
    Overlay,
}

/// `--layer` で受け付ける値。man ページと補完（`man/`・`completions/`）の値は、テストでこれと照合する。
pub const LAYERS: [(&str, LayerName); 4] = [
    ("background", LayerName::Background),
    ("bottom", LayerName::Bottom),
    ("top", LayerName::Top),
    ("overlay", LayerName::Overlay),
];

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Opt {
    Help,
    Version,
    Perf,
    Output,
    Fps,
    Scale,
    Memory,
    Layer,
}

pub struct OptSpec {
    pub opt: Opt,
    pub short: &'static str,
    pub long: &'static str,
}

/// コマンドのオプションの一覧。`parse()` はこの一覧でオプションを見分ける。
/// man ページと補完（`man/`・`completions/`）のオプションは、テストでこれと照合する。
pub const OPTIONS: [OptSpec; 8] = [
    OptSpec {
        opt: Opt::Help,
        short: "-h",
        long: "--help",
    },
    OptSpec {
        opt: Opt::Version,
        short: "-v",
        long: "--version",
    },
    OptSpec {
        opt: Opt::Output,
        short: "-o",
        long: "--output",
    },
    OptSpec {
        opt: Opt::Fps,
        short: "-f",
        long: "--fps",
    },
    OptSpec {
        opt: Opt::Scale,
        short: "-s",
        long: "--scale",
    },
    OptSpec {
        opt: Opt::Layer,
        short: "-l",
        long: "--layer",
    },
    OptSpec {
        opt: Opt::Memory,
        short: "-m",
        long: "--memory",
    },
    OptSpec {
        opt: Opt::Perf,
        short: "-p",
        long: "--perf",
    },
];

fn find_option(arg: &str) -> Option<Opt> {
    OPTIONS
        .iter()
        .find(|o| arg == o.short || arg == o.long)
        .map(|o| o.opt)
}

#[derive(Debug, Clone, PartialEq)]
pub struct Args {
    pub fps: f64,
    /// 出力の解像度に対する、描画する解像度の倍率。
    pub render_scale: f64,
    pub layer: LayerName,
    pub output: OutputSelector,
    /// `--perf`: 負荷を標準エラー出力へ出し続ける。
    pub perf: bool,
    /// `--memory`: Lua のヒープとデコードした画素の、それぞれの上限（バイト）。None は上限なし（#132）。
    pub memory_limit: Option<u64>,
    pub script: PathBuf,
}

#[derive(Debug, PartialEq)]
pub enum ParseResult {
    Run(Args),
    Help,
    Version,
}

/// `--version` で出す文字列。版は `Cargo.toml` の `version` から取る。
pub const VERSION: &str = concat!("moonshade ", env!("CARGO_PKG_VERSION"));

pub fn parse<I: IntoIterator<Item = String>>(args: I) -> Result<ParseResult, String> {
    let mut fps = 60.0;
    let mut render_scale = 1.0;
    let mut layer = LayerName::Background;
    let mut output = OutputSelector::All;
    let mut perf = false;
    let mut memory_limit = Some(DEFAULT_MEMORY_LIMIT);
    let mut positional = Vec::new();
    let mut iter = args.into_iter();
    while let Some(arg) = iter.next() {
        let Some(opt) = find_option(&arg) else {
            if arg.starts_with('-') && arg != "-" {
                return Err(format!("unknown option: {arg}"));
            }
            positional.push(arg);
            continue;
        };
        match opt {
            Opt::Help => return Ok(ParseResult::Help),
            Opt::Version => return Ok(ParseResult::Version),
            Opt::Perf => perf = true,
            Opt::Output => {
                let v = iter.next().ok_or(format!("{arg} requires a value"))?;
                output = OutputSelector::Name(v);
            }
            Opt::Fps => {
                let v = iter.next().ok_or(format!("{arg} requires a value"))?;
                fps = v
                    .parse::<f64>()
                    .ok()
                    .filter(|f| f.is_finite() && *f > 0.0)
                    .ok_or_else(|| format!("invalid {arg} value: {v}"))?;
            }
            Opt::Scale => {
                let v = iter.next().ok_or(format!("{arg} requires a value"))?;
                render_scale = v
                    .parse::<f64>()
                    .ok()
                    .filter(|s| (SCALE_MIN..=SCALE_MAX).contains(s))
                    .ok_or_else(|| {
                        format!("invalid {arg} value: {v} (must be {SCALE_MIN} to {SCALE_MAX})")
                    })?;
            }
            Opt::Memory => {
                let v = iter.next().ok_or(format!("{arg} requires a value"))?;
                let mib = v
                    .parse::<u64>()
                    .ok()
                    .filter(|m| m.checked_mul(MIB).is_some())
                    .ok_or_else(|| format!("invalid {arg} value: {v} (MiB, 0 for no limit)"))?;
                memory_limit = (mib != 0).then(|| mib * MIB);
            }
            Opt::Layer => {
                let v = iter.next().ok_or(format!("{arg} requires a value"))?;
                layer = LAYERS
                    .iter()
                    .find(|(name, _)| *name == v)
                    .map(|(_, l)| *l)
                    .ok_or_else(|| format!("invalid {arg} value: {v}"))?;
            }
        }
    }
    let script = match <[String; 1]>::try_from(positional) {
        Ok([script]) => script,
        Err(p) if p.is_empty() => return Err("missing <wallpaper.lua|wallpaper.glsl>".into()),
        Err(_) => {
            return Err(
                "expected only one wallpaper file (choose an output with -o NAME; all outputs by default)"
                    .into(),
            );
        }
    };
    Ok(ParseResult::Run(Args {
        fps,
        render_scale,
        layer,
        output,
        perf,
        memory_limit,
        script: PathBuf::from(script),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    fn p(args: &[&str]) -> Result<ParseResult, String> {
        parse(args.iter().map(|s| s.to_string()))
    }

    fn run(args: &[&str]) -> Args {
        match p(args) {
            Ok(ParseResult::Run(a)) => a,
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn version_flag_wins_over_other_args() {
        assert_eq!(p(&["-v"]), Ok(ParseResult::Version));
        assert_eq!(p(&["--version"]), Ok(ParseResult::Version));
        assert_eq!(p(&["a.lua", "--version"]), Ok(ParseResult::Version));
        assert!(p(&["-V", "a.lua"]).is_err());
        assert_eq!(VERSION, format!("moonshade {}", env!("CARGO_PKG_VERSION")));
    }

    #[test]
    fn defaults_to_all_outputs() {
        assert_eq!(
            run(&["a.lua"]),
            Args {
                fps: 60.0,
                render_scale: 1.0,
                layer: LayerName::Background,
                output: OutputSelector::All,
                perf: false,
                memory_limit: Some(1024 * 1024 * 1024),
                script: "a.lua".into()
            }
        );
    }

    #[test]
    fn parses_options() {
        let a = run(&["-o", "DP-1", "--fps", "24", "--layer", "overlay", "a.lua"]);
        assert_eq!(a.output, OutputSelector::Name("DP-1".into()));
        assert_eq!(a.fps, 24.0);
        assert_eq!(a.layer, LayerName::Overlay);
        let a = run(&["a.lua", "--output", "HDMI-A-1"]);
        assert_eq!(a.output, OutputSelector::Name("HDMI-A-1".into()));
        let a = run(&["-f", "120", "-l", "top", "a.lua"]);
        assert_eq!(a.fps, 120.0);
        assert_eq!(a.layer, LayerName::Top);
    }

    #[test]
    fn parses_perf() {
        assert!(run(&["-p", "a.lua"]).perf);
        assert!(run(&["a.lua", "--perf"]).perf);
        assert!(!run(&["a.lua"]).perf);
        // -s は --scale のまま。
        assert!(p(&["-s", "a.lua"]).is_err());
    }

    #[test]
    fn parses_scale_within_range() {
        assert_eq!(run(&["-s", "0.5", "a.lua"]).render_scale, 0.5);
        assert_eq!(run(&["--scale", "0.25", "a.lua"]).render_scale, 0.25);
        assert_eq!(run(&["-s", "2", "a.lua"]).render_scale, 2.0);
    }

    #[test]
    fn rejects_scale_out_of_range() {
        assert!(p(&["-s", "0.24", "a.lua"]).is_err());
        assert!(p(&["-s", "2.01", "a.lua"]).is_err());
        assert!(p(&["-s", "0", "a.lua"]).is_err());
        assert!(p(&["-s", "-1", "a.lua"]).is_err());
        assert!(p(&["-s", "NaN", "a.lua"]).is_err());
        assert!(p(&["-s", "inf", "a.lua"]).is_err());
        assert!(p(&["-s", "half", "a.lua"]).is_err());
        assert!(p(&["-s"]).is_err());
    }

    #[test]
    fn parses_memory_in_mib() {
        assert_eq!(run(&["-m", "2048", "a.lua"]).memory_limit, Some(2 << 30));
        assert_eq!(run(&["--memory", "1", "a.lua"]).memory_limit, Some(1 << 20));
        // 0 は上限なし。
        assert_eq!(run(&["--memory", "0", "a.lua"]).memory_limit, None);
        // バイトにしてあふれない最大の値。
        let max = u64::MAX / MIB;
        assert_eq!(
            run(&["-m", &max.to_string(), "a.lua"]).memory_limit,
            Some(max * MIB)
        );
    }

    #[test]
    fn rejects_bad_memory() {
        assert_eq!(
            p(&["--memory", "1G", "a.lua"]),
            Err("invalid --memory value: 1G (MiB, 0 for no limit)".into())
        );
        assert!(p(&["-m", "-1", "a.lua"]).is_err());
        assert!(p(&["-m", "1.5", "a.lua"]).is_err());
        assert!(p(&["-m", "", "a.lua"]).is_err());
        assert!(p(&["-m", &(u64::MAX / MIB + 1).to_string(), "a.lua"]).is_err());
        assert!(p(&["-m", "18446744073709551616", "a.lua"]).is_err());
        assert!(p(&["-m"]).is_err());
        assert!(p(&["a.lua", "--memory"]).is_err());
    }

    /// `text` の中の、`prefix` の直後に続く英小文字と `-` の並びを集める（空のものは除く）。
    fn names_after(text: &str, prefix: &str) -> BTreeSet<String> {
        text.match_indices(prefix)
            .map(|(i, _)| {
                text[i + prefix.len()..]
                    .chars()
                    .take_while(|c| c.is_ascii_lowercase() || *c == '-')
                    .collect::<String>()
            })
            .filter(|n| !n.is_empty())
            .collect()
    }

    fn long_names() -> BTreeSet<String> {
        OPTIONS.iter().map(|o| o.long[2..].to_string()).collect()
    }

    fn layer_list() -> String {
        LAYERS.map(|(name, _)| name).join(" ")
    }

    #[test]
    fn options_and_layers_are_unique() {
        assert_eq!(long_names().len(), OPTIONS.len());
        let shorts: BTreeSet<_> = OPTIONS.iter().map(|o| o.short).collect();
        assert_eq!(shorts.len(), OPTIONS.len());
        let opts: Vec<_> = OPTIONS.iter().map(|o| o.opt).collect();
        for (i, o) in opts.iter().enumerate() {
            assert!(!opts[i + 1..].contains(o), "{o:?}");
        }
        for o in &OPTIONS {
            assert!(USAGE.contains(&format!("[{}", o.short)), "{}", o.short);
            assert_eq!(find_option(o.short), Some(o.opt));
            assert_eq!(find_option(o.long), Some(o.opt));
        }
        for (name, layer) in LAYERS {
            assert_eq!(run(&["-l", name, "a.lua"]).layer, layer);
        }
        assert!(USAGE.contains(&format!("[-l {}]", layer_list().replace(' ', "|"))));
    }

    #[test]
    fn man_page_matches_options() {
        let man = include_str!("../man/moonshade.1");
        assert_eq!(names_after(man, "\\-\\-"), long_names());
        for o in &OPTIONS {
            let item = format!(".BR \\{} \", \" \\-\\{}", o.short, &o.long[1..]);
            assert!(man.contains(&item), "{item}");
        }
        for (name, _) in LAYERS {
            assert!(man.contains(&format!(".BR {name}")) || man.contains(&format!(".B {name}")));
        }
    }

    #[test]
    fn bash_completion_matches_options() {
        let bash = include_str!("../completions/moonshade.bash");
        assert_eq!(names_after(bash, "--"), long_names());
        for o in &OPTIONS {
            assert!(
                bash.contains(&format!("{} {}", o.short, o.long)),
                "{}",
                o.long
            );
        }
        assert!(bash.contains(&format!("'{}'", layer_list())));
    }

    #[test]
    fn zsh_completion_matches_options() {
        let zsh = include_str!("../completions/_moonshade");
        assert_eq!(names_after(zsh, "--"), long_names());
        for o in &OPTIONS {
            assert!(
                zsh.contains(&format!("{{{},{}}}", o.short, o.long)),
                "{}",
                o.long
            );
        }
        assert!(zsh.contains(&format!(":layer:({})", layer_list())));
    }

    #[test]
    fn fish_completion_matches_options() {
        let fish = include_str!("../completions/moonshade.fish");
        assert_eq!(names_after(fish, "-l "), long_names());
        for o in &OPTIONS {
            assert!(
                fish.contains(&format!("-s {} -l {}", &o.short[1..], &o.long[2..])),
                "{}",
                o.long
            );
        }
        assert!(fish.contains(&format!("-a '{}'", layer_list())));
    }

    #[test]
    fn rejects_bad_input() {
        assert!(p(&[]).is_err());
        assert!(p(&["--fps", "0", "a.lua"]).is_err());
        assert!(p(&["--fps"]).is_err());
        assert!(p(&["-o"]).is_err());
        assert!(p(&["-f"]).is_err());
        assert!(p(&["-l", "middle", "a.lua"]).is_err());
        assert!(p(&["*", "a.lua"]).is_err());
        assert!(p(&["--bogus", "a.lua"]).is_err());
        assert!(p(&["-x", "a.lua"]).is_err());
        assert!(p(&["--layer", "middle", "a.lua"]).is_err());
        assert_eq!(p(&["-h"]), Ok(ParseResult::Help));
    }
}
