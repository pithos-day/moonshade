#!/bin/sh
# 使い方: build.sh <保存先>
# moonshade・neowall・papertoy に渡すのと同じ GLSL を、linux-wallpaperengine のシーンに包む。
# 描いた絵は上下が逆に出るので、y を反転して渡す。
# シーンが読むのは、ここで作るファイルと本体に組み込まれたものだけなので、--assets-dir は空のディレクトリでよい。
set -eu
here=$(cd "$(dirname "$0")" && pwd)
mkdir -p "$1/assets"
for src in "$here/../geometry.glsl" "$here/../glow.glsl" "$here/../../../../examples/aurora.glsl"; do
    name=$(basename "$src" .glsl)
    out=$1/$name
    mkdir -p "$out/models" "$out/materials" "$out/shaders"
    cat > "$out/project.json" <<JSON
{ "title": "$name", "type": "scene", "file": "scene.json" }
JSON
    cat > "$out/scene.json" <<'JSON'
{
  "camera": { "center": "0 0 -1", "eye": "0 0 0", "up": "0 1 0" },
  "general": { "orthogonalprojection": { "width": 1920, "height": 1200 }, "clearcolor": "0 0 0" },
  "objects": [
    { "id": 1, "name": "shader", "image": "models/shader.json", "origin": "960 600 0", "size": "1920 1200" }
  ]
}
JSON
    echo '{ "material": "materials/shader.json", "width": 1920, "height": 1200, "fullscreen": true }' > "$out/models/shader.json"
    echo '{ "passes": [ { "shader": "wallpaper", "blending": "normal", "cullmode": "nocull", "depthtest": "disabled", "depthwrite": "disabled" } ] }' > "$out/materials/shader.json"
    cat > "$out/shaders/wallpaper.vert" <<'GLSL'
attribute vec3 a_Position;
uniform mat4 g_ModelViewProjectionMatrix;
void main() {
    gl_Position = mul(vec4(a_Position, 1.0), g_ModelViewProjectionMatrix);
}
GLSL
    {
        echo 'uniform float g_Time;'
        echo '#define iTime g_Time'
        echo '#define iMouse vec4(0.0)'
        echo '#define iResolution vec3(1920.0, 1200.0, 1.0)'
        cat "$src"
        echo 'void main() { mainImage(gl_FragColor, vec2(gl_FragCoord.x, iResolution.y - gl_FragCoord.y)); gl_FragColor.a = 1.0; }'
    } > "$out/shaders/wallpaper.frag"
done
