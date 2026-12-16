#!/bin/sh
# リリースのタグ・Cargo.toml の version・CHANGELOG.md の節の見出しが同じ版かを確かめ、
# その版の節の中身（見出しの行を除く）を標準出力に出す。食い違うと終了コード 1 で終わる（#168）
# 相対リンクは、リリースのページでも開けるように https://github.com/<リポジトリ>/blob/<タグ>/<パス> にする。
# リポジトリは環境変数 GITHUB_REPOSITORY（GitHub Actions が設定する）、なければ pithos-day/moonshade
#
# 使い方: scripts/release-notes.sh <タグ> [Cargo.toml] [CHANGELOG.md]
set -eu

fail() {
    echo "release-notes: $*" >&2
    exit 1
}

[ $# -ge 1 ] || fail "usage: $0 <tag> [Cargo.toml] [CHANGELOG.md]"
tag=$1
cargo_toml=${2:-Cargo.toml}
changelog=${3:-CHANGELOG.md}

case $tag in
v[0-9]*) version=${tag#v} ;;
*) fail "tag '$tag' is not v<version>" ;;
esac

# [package] の節の version
cargo_version=$(awk '
    /^\[/ { in_package = ($0 == "[package]") }
    in_package && /^version[ \t]*=/ {
        sub(/^version[ \t]*=[ \t]*"/, ""); sub(/".*$/, ""); print; exit
    }
' "$cargo_toml")
[ "$cargo_version" = "$version" ] ||
    fail "tag '$tag' does not match version '$cargo_version' in $cargo_toml"

# "## [<版>] - <日付>" の次の行から、次の "## " の見出しかリンクの定義（"[x]: "）の前まで。
# 前後の空行は除く
notes=$(awk -v heading="## [$version] - " '
    found && (/^## / || /^\[[^]]+\]: /) { exit }
    found { print }
    index($0, heading) == 1 { found = 1 }
' "$changelog" | awk '
    NF { started = 1 }
    started { lines[++n] = $0 }
    END { while (n > 0 && lines[n] ~ /^[ \t]*$/) n--; for (i = 1; i <= n; i++) print lines[i] }
')
grep -q "^## \[$(printf '%s' "$version" | sed 's/[.]/\\./g')\] - " "$changelog" ||
    fail "no section '## [$version] - <date>' in $changelog"
[ -n "$notes" ] || fail "section '## [$version]' in $changelog is empty"

# "](パス)" のうち、スキーム（https: など）・"#"・"/" で始まらないものを書き換える
repository=${GITHUB_REPOSITORY:-pithos-day/moonshade}
printf '%s\n' "$notes" |
    BASE="https://github.com/$repository/blob/$tag/" perl -CSD -pe \
        's{\]\((?![A-Za-z][A-Za-z0-9+.-]*:|#|/)([^)\s]+)\)}{]($ENV{BASE}$1)}g'
