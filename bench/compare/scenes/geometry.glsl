// 計測用の geometry。geometry.lua と同じ表・同じ式で、同じ絵を描く。
// GLSL の側が不利にならないように、次のとおり無駄な計算を省いてある。
// - 乱数（sin）を毎ピクセル計算せず、初期位置と速度を定数の表にする
// - 距離は 2 乗のまま比べ、線の近くのピクセルだけで sqrt と割り算をする
// @moonshade 1

const int N = 25;
// x, y, vx, vy（位置は画面に対する割合、左下が原点）
const vec4 POINTS[N] = vec4[N](
    vec4(0.4521, 0.2335, 0.4214, -0.1514),
    vec4(0.2841, 0.7846, -0.2330, 0.1284),
    vec4(0.4631, 0.9342, -0.4066, -0.2867),
    vec4(0.7593, 0.0287, 0.1930, -0.4020),
    vec4(0.5704, 0.7261, -0.3402, -0.2750),
    vec4(0.6622, 0.8031, 0.2587, -0.2653),
    vec4(0.4576, 0.1296, 0.0323, 0.1453),
    vec4(0.6786, 0.1651, -0.1203, 0.2701),
    vec4(0.9199, 0.4781, 0.3645, -0.0088),
    vec4(0.4362, 0.6022, -0.1309, -0.2480),
    vec4(0.9031, 0.7331, 0.1972, -0.0772),
    vec4(0.4552, 0.2006, -0.2630, -0.4723),
    vec4(0.9417, 0.8798, -0.4785, 0.2274),
    vec4(0.5777, 0.5455, -0.4600, 0.3607),
    vec4(0.2795, 0.7037, -0.4231, 0.0087),
    vec4(0.7381, 0.2606, -0.3674, -0.1796),
    vec4(0.5895, 0.3950, 0.3596, -0.1261),
    vec4(0.6261, 0.6645, 0.1230, 0.4439),
    vec4(0.0246, 0.8942, 0.2633, -0.2479),
    vec4(0.8164, 0.6391, 0.1028, 0.0398),
    vec4(0.4154, 0.6453, -0.4880, -0.4725),
    vec4(0.9958, 0.3110, -0.2838, 0.1489),
    vec4(0.0872, 0.5278, -0.1503, -0.2048),
    vec4(0.3242, 0.1147, 0.0931, 0.3691),
    vec4(0.6757, 0.0969, 0.4285, -0.4606)
);
const float RADIUS = 1.8;       // 点の半径（ピクセル）
const float LINE_WIDTH = 1.2;   // 線の太さ（ピクセル）
const float LINE_THRESH = 0.6;  // 線を引く距離（画面の高さに対する割合）
const float SPEED = 2.0;
const int MAX_LINES = 5;        // 1 点から引く線の上限

void mainImage(out vec4 fragColor, in vec2 fragCoord) {
    float thresh = LINE_THRESH * iResolution.y;
    float reach = LINE_WIDTH * 0.5 + 0.5;  // 線の中心から、色が付くいちばん遠い所まで
    vec2 pts[N];
    for (int i = 0; i < N; i++) {
        pts[i] = fract(POINTS[i].xy + POINTS[i].zw * (iTime * SPEED / iResolution.y)) * iResolution.xy;
    }

    float light = 0.0;
    for (int i = 0; i < N; i++) {
        vec2 a = pts[i];
        vec2 pa = fragCoord - a;
        float d2 = dot(pa, pa);
        if (d2 < (RADIUS + 0.5) * (RADIUS + 0.5)) {
            light += clamp(RADIUS + 0.5 - sqrt(d2), 0.0, 1.0);
        }
        int count = 0;
        for (int j = i + 1; j < N; j++) {
            vec2 ab = pts[j] - a;
            float len2 = dot(ab, ab);
            if (len2 >= thresh * thresh) continue;
            float side = pa.x * ab.y - pa.y * ab.x;
            if (side * side < reach * reach * len2) {
                float h = clamp(dot(pa, ab) / len2, 0.0, 1.0);
                float d = length(pa - ab * h);
                light += (1.0 - sqrt(len2) / thresh) * clamp(reach - d, 0.0, 1.0);
            }
            if (++count >= MAX_LINES) break;
        }
    }
    fragColor = vec4(vec3(0.039) + vec3(0.773, 0.784, 0.776) * light * 0.5, 1.0);
}
