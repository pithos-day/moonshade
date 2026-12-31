#!/bin/sh
# 使い方: awww.sh <出力> <WebP> : awww-daemon を起動し、画像を渡す
R=$(dirname "$(realpath "$0")")
export LD_LIBRARY_PATH=$R/sysroot/usr/lib PATH=$R/sysroot/usr/bin:$PATH
(sleep 1; awww img -o "$1" --transition-type none "$2") &
exec awww-daemon --no-cache
