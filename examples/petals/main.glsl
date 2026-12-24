// 月夜に花びらが舞う壁紙。花びらは Lua（petals.lua）で動かして描き、空と光のにじみは GLSL で描く。
// Lua の絵を Buffer A・B で横と縦にぼかし、花びらのまわりのにじみにする。ぼかした絵は粗くてよいので、
// 縦横半分の RGBA16F にして軽くする。
// @moonshade 1.1
// @lua petals.lua
// @bufferA blur_x.glsl format=rgba16f scale=0.5
// @bufferB blur_y.glsl format=rgba16f scale=0.5
// @iChannel0 lua
// @iChannel1 bufferB

float hash(vec2 p) {
    return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453);
}

float noise(vec2 p) {
    vec2 i = floor(p), f = fract(p);
    f = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash(i), hash(i + vec2(1.0, 0.0)), f.x),
               mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), f.x), f.y);
}

float fbm(vec2 p) {
    float v = 0.0, a = 0.5;
    for (int i = 0; i < 5; i++) {
        v += a * noise(p);
        p = p * 2.03 + 17.0;
        a *= 0.5;
    }
    return v;
}

vec3 sky(vec2 uv, vec2 p) {
    vec3 col = mix(vec3(0.10, 0.07, 0.17), vec3(0.015, 0.02, 0.06), smoothstep(0.0, 0.9, uv.y));
    vec2 cell = floor(gl_FragCoord.xy / 3.0);
    col += step(0.9985, hash(cell)) * (0.3 + 0.3 * sin(iTime + hash(cell + 7.0) * 40.0)) * uv.y;

    // 月と、そのまわりの光。
    float d = length(p - vec2(0.42, 0.2));
    float moon = smoothstep(0.122, 0.118, d);
    vec3 surface = vec3(1.0, 0.95, 0.86) * (0.72 + 0.35 * fbm(p * 14.0));
    col = mix(col, surface, moon);
    col += vec3(0.55, 0.45, 0.6) * 0.035 / (d * d + 0.05) * (1.0 - moon);

    // 流れる薄い雲。
    float cloud = smoothstep(0.45, 0.95, fbm(vec2(p.x * 1.6 - iTime * 0.015, p.y * 4.5)));
    return mix(col, vec3(0.23, 0.18, 0.32), cloud * 0.55);
}

void mainImage(out vec4 fragColor, in vec2 fragCoord) {
    vec2 uv = fragCoord / iResolution.xy;
    vec2 p = (fragCoord - 0.5 * iResolution.xy) / iResolution.y;
    vec3 col = sky(uv, p);

    // にじみは光として足し、花びらは不透明度に応じて重ねる（Lua の絵の色には、アルファが掛けてある）。
    col += texture(iChannel1, uv).rgb * 0.55;
    vec4 petals = texture(iChannel0, uv);
    col = petals.rgb + col * (1.0 - petals.a);

    col *= 1.0 - 0.35 * dot(p, p);
    fragColor = vec4(col + (hash(fragCoord) - 0.5) / 255.0, 1.0);
}
