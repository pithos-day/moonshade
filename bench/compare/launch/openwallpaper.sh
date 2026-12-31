#!/bin/sh
# 使い方: openwallpaper.sh <出力> <scene.wasm> : WASM を機械語にする wallpaperd-wamrc を PATH に入れて動かす
# （見つからないとインタープリターで動き、CPU の負荷が上がる）
R=$(dirname "$(realpath "$0")")
export PATH=$R/bin:$PATH
exec wallpaperd --display="$1" --no-audio "$2"
