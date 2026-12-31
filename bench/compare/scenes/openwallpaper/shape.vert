#version 460
layout(std140, set = 1, binding = 0) uniform U { vec2 size; };
layout(location = 0) in vec4 a_geom;
layout(location = 1) in float a_radius;
layout(location = 2) in uint a_kind;
layout(location = 3) in uint a_color;
layout(location = 4) in uint a_color2;
layout(location = 0) out vec2 v_p;
layout(location = 1) flat out vec2 v_s;
layout(location = 2) flat out uint v_kind;
layout(location = 3) flat out vec4 v_color;
layout(location = 4) flat out vec4 v_color2;

void main() {
    vec2 k = vec2(gl_VertexIndex & 1, gl_VertexIndex >> 1);
    vec2 pos;
    if (a_kind == 0u) {
        // カプセル: a を原点、b の向きを x 軸にした座標
        vec2 d = a_geom.zw - a_geom.xy;
        float len = length(d);
        vec2 u = len > 0.0 ? d / len : vec2(1.0, 0.0);
        float r = a_radius + 0.5;
        v_p = mix(vec2(-r), vec2(len + r, r), k);
        v_s = vec2(len, a_radius);
        pos = a_geom.xy + u * v_p.x + vec2(-u.y, u.x) * v_p.y;
    } else {
        v_s = a_geom.zw;
        v_p = (k * 2.0 - 1.0) * (v_s + 1.0);
        pos = a_geom.xy + v_p;
    }
    v_kind = a_kind;
    v_color = unpackUnorm4x8(a_color);
    v_color2 = unpackUnorm4x8(a_color2);
    gl_Position = vec4(pos.x / size.x * 2.0 - 1.0, 1.0 - pos.y / size.y * 2.0, 0.0, 1.0);
}
