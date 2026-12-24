// Buffer A: Lua の絵を横にぼかす。
// @iChannel0 lua

void mainImage(out vec4 fragColor, in vec2 fragCoord) {
    vec2 uv = fragCoord / iResolution.xy;
    float step_ = iResolution.y / 540.0 / iResolution.x;
    vec4 sum = vec4(0.0);
    float total = 0.0;
    for (int i = -12; i <= 12; i++) {
        float w = exp(-float(i * i) / 60.0);
        sum += w * texture(iChannel0, uv + vec2(float(i) * step_, 0.0));
        total += w;
    }
    fragColor = sum / total;
}
