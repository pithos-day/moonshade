#version 460
layout(location = 0) in float v_t;
layout(location = 0) out vec4 o_color;
void main() {
    o_color = vec4(mix(vec3(0.04, 0.05, 0.12), vec3(0.10, 0.16, 0.24), v_t), 1.0);
}
