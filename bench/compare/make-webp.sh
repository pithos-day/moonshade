#!/bin/sh
# 使い方: make-webp.sh <保存先> [フレーム数]
# moonshade で描いた絵（1920x1200・60 fps、既定は 300 フレーム = 5 秒）を、awww 用の可逆 WebP にする。
# 前もって export-frames.patch を当てておく。
set -eu
cd "$(dirname "$0")/../.."
out=$1
frames=${2:-300}
mkdir -p "$out"
cargo test --release --no-run 2>/dev/null

encode() {
    scene=$1
    name=$(basename "${scene%.*}")
    fifo=$out/$name.fifo
    rm -f "$fifo"
    mkfifo "$fifo"
    ffmpeg -v error -y -f rawvideo -pix_fmt rgba -s 1920x1200 -r 60 -i "$fifo" -pix_fmt bgra \
        -c:v libwebp_anim -lossless 1 -compression_level 0 -quality 0 -loop 0 "$out/$name.webp" < /dev/null &
    ff=$!
    if EXPORT_SCENE=$scene EXPORT_FRAMES=$frames EXPORT_OUT=$fifo \
        cargo test --release export_frames -- --ignored > "$out/$name.log" 2>&1 && wait $ff; then
        echo "$name"
    else
        echo "FAIL $name"
    fi
    rm -f "$fifo"
}

encode bench/compare/scenes/geometry.lua &
encode bench/compare/scenes/glow.lua &
encode examples/tree.lua &
encode examples/aurora.glsl &
wait
