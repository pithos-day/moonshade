#!/bin/sh
# 使い方: gslapper.sh <出力> <動画> : gSlapper を 60 fps で動かす（既定の上限は 30 fps）
R=$(dirname "$(realpath "$0")")
export LD_LIBRARY_PATH=$R/sysroot/usr/lib GST_PLUGIN_PATH=$R/sysroot/usr/lib/gstreamer-1.0 PATH=$R/gs/usr/bin:$PATH GST_REGISTRY=$R/gst-registry.bin
exec gslapper -r 60 --no-save-state -o "no-audio loop" "$1" "$2"
