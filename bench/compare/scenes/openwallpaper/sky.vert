#version 460
layout(location = 0) out float v_t;
void main() {
    vec2 p = vec2((gl_VertexIndex & 1) * 4 - 1, (gl_VertexIndex >> 1) * 4 - 1);
    v_t = 0.5 - p.y * 0.5;
    gl_Position = vec4(p, 0.0, 1.0);
}
