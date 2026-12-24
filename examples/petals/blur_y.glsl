// Buffer B: Buffer A の結果を縦にぼかす。
// @iChannel0 bufferA

void mainImage(out vec4 fragColor, in vec2 fragCoord) {
    vec2 uv = fragCoord / iResolution.xy;
    vec4 sum = vec4(0.0);
    float total = 0.0;
    for (int i = -12; i <= 12; i++) {
        float w = exp(-float(i * i) / 60.0);
        sum += w * texture(iChannel0, uv + vec2(0.0, float(i) / 540.0));
        total += w;
    }
    fragColor = sum / total;
}
