#version 460
layout(location = 0) in vec2 v_p;
layout(location = 1) flat in vec2 v_s;
layout(location = 2) flat in uint v_kind;
layout(location = 3) flat in vec4 v_color;
layout(location = 4) flat in vec4 v_color2;
layout(location = 0) out vec4 o_color;

void main() {
    float d;
    vec4 c = v_color;
    if (v_kind == 0u) {
        d = length(vec2(v_p.x - clamp(v_p.x, 0.0, v_s.x), v_p.y)) - v_s.y;
    } else {
        vec2 q = v_p / v_s;
        float k = length(q);
        d = (k - 1.0) * k / max(length(q / v_s), 1e-6);
        c = mix(v_color, v_color2, min(k, 1.0));
    }
    float a = clamp(0.5 - d, 0.0, 1.0);
    if (a <= 0.0) discard;
    o_color = c * a;
}
