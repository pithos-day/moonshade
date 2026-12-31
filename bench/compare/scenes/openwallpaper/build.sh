#!/bin/sh
# 使い方: build.sh <openwallpaper のソース> <保存先>
# <保存先>/geometry/scene.wasm と <保存先>/tree/scene.wasm を作る。zig（WASI の C コンパイラー）と glslc が要る。
set -eu
src=$(cd "$1" && pwd)
mkdir -p "$2"
out=$(cd "$2" && pwd)
cd "$(dirname "$0")"
for name in geometry tree; do
    mkdir -p "$out/$name"
    ${WASM_CC:-zig cc -target wasm32-wasi} "$name.c" -o "$out/$name/scene.wasm" \
        -I"$src/include" -I"$src/examples" -mexec-model=reactor -Wl,--import-symbols -O3 -flto -s
    glslc -O -fshader-stage=vertex shape.vert -o "$out/$name/shape.vert.spv"
    glslc -O -fshader-stage=fragment shape.frag -o "$out/$name/shape.frag.spv"
done
glslc -O -fshader-stage=vertex sky.vert -o "$out/tree/sky.vert.spv"
glslc -O -fshader-stage=fragment sky.frag -o "$out/tree/sky.frag.spv"
