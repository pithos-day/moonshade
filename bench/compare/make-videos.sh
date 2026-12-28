#!/bin/sh
# 使い方: make-videos.sh <保存先>
# moonshade で描いた絵（1920x1200・60 fps・60 秒）を、H.264 と AV1 の動画にする。
# 前もって export-frames.patch を v1.1.0 に当てておく（`git apply bench/compare/export-frames.patch`）。
# 1 つできるたびに「<名前>」を 1 行、失敗したら「FAIL <名前>」を標準出力に出す。
set -eu
cd "$(dirname "$0")/../.."
out=$1
mkdir -p "$out"
cargo test --release --no-run 2>/dev/null

encode() {
    scene=$1
    name=$(basename "${scene%.*}")
    fifo=$out/$name.fifo
    rm -f "$fifo"
    mkfifo "$fifo"
    ffmpeg -v error -y -f rawvideo -pix_fmt rgba -s 1920x1200 -r 60 -i "$fifo" \
        -vf scale=out_color_matrix=bt709:out_range=tv,format=yuv420p \
        -colorspace bt709 -color_primaries bt709 -color_trc bt709 -color_range tv \
        -c:v libx264 -preset slow -crf 18 -profile:v high -threads 4 "$out/$name.h264.mp4" \
        -vf scale=out_color_matrix=bt709:out_range=tv,format=yuv420p \
        -colorspace bt709 -color_primaries bt709 -color_trc bt709 -color_range tv \
        -c:v libsvtav1 -preset 6 -crf 24 -svtav1-params lp=4 "$out/$name.av1.mp4" < /dev/null &
    ff=$!
    if EXPORT_SCENE=$scene EXPORT_FRAMES=3600 EXPORT_OUT=$fifo \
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
