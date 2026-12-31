#!/bin/sh
# 使い方: lwe.sh <出力> <シーンのディレクトリ> : linux-wallpaperengine を音なしで動かす
# --fps 60 では 40〜53 fps まで下がるので、上限を上げ、画面の 60 Hz に合わせて描かせる
R=$(dirname "$(realpath "$0")")
export LD_LIBRARY_PATH=$R/sysroot/usr/lib
export DBUS_SESSION_BUS_ADDRESS=${DBUS_SESSION_BUS_ADDRESS:-$(tr '\0' '\n' < /proc/$(pgrep -xo niri)/environ | sed -n 's/^DBUS_SESSION_BUS_ADDRESS=//p')}
export XDG_SESSION_TYPE=wayland
cd "$R/src/linux-wallpaperengine/build/output"
exec ./linux-wallpaperengine --silent --no-audio-processing --fps 240 --assets-dir "$R/lwe/assets" --screen-root "$1" --bg "$2"
