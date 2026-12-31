// moonshade の noise（src/lua_noise.rs）の 1〜3 次元を C に移したもの。値は 0〜1。
// もとは Stefan Gustavson の Noise1234・SimplexNoise1234（public domain）。
#ifndef NOISE_H
#define NOISE_H

#include <math.h>
#include <stdint.h>

static const uint8_t PERM[256] = {
    151, 160, 137, 91, 90, 15, 131, 13, 201, 95, 96, 53, 194, 233, 7, 225, 140, 36, 103, 30, 69,
    142, 8, 99, 37, 240, 21, 10, 23, 190, 6, 148, 247, 120, 234, 75, 0, 26, 197, 62, 94, 252, 219,
    203, 117, 35, 11, 32, 57, 177, 33, 88, 237, 149, 56, 87, 174, 20, 125, 136, 171, 168, 68, 175,
    74, 165, 71, 134, 139, 48, 27, 166, 77, 146, 158, 231, 83, 111, 229, 122, 60, 211, 133, 230,
    220, 105, 92, 41, 55, 46, 245, 40, 244, 102, 143, 54, 65, 25, 63, 161, 1, 216, 80, 73, 209, 76,
    132, 187, 208, 89, 18, 169, 200, 196, 135, 130, 116, 188, 159, 86, 164, 100, 109, 198, 173,
    186, 3, 64, 52, 217, 226, 250, 124, 123, 5, 202, 38, 147, 118, 126, 255, 82, 85, 212, 207, 206,
    59, 227, 47, 16, 58, 17, 182, 189, 28, 42, 223, 183, 170, 213, 119, 248, 152, 2, 44, 154, 163,
    70, 221, 153, 101, 155, 167, 43, 172, 9, 129, 22, 39, 253, 19, 98, 108, 110, 79, 113, 224, 232,
    178, 185, 112, 104, 218, 246, 97, 228, 251, 34, 242, 193, 238, 210, 144, 12, 191, 179, 162,
    241, 81, 51, 145, 235, 249, 14, 239, 107, 49, 192, 214, 31, 181, 199, 106, 157, 184, 84, 204,
    176, 115, 121, 50, 45, 127, 4, 150, 254, 138, 236, 205, 93, 222, 114, 67, 29, 24, 72, 243, 141,
    128, 195, 78, 66, 215, 61, 156, 180,
};

static inline int perm(int i) { return PERM[i & 255]; }
static inline int cell(double x) { return x > 0 ? (int)x : (int)x - 1; }
static inline double fade(double t) { return t * t * t * (t * (t * 6 - 15) + 10); }
static inline double lerp(double t, double a, double b) { return a + t * (b - a); }

static inline double grad1(int h, double x) {
    double g = 1 + (h & 7);
    return (h & 8 ? -g : g) * x;
}
static inline double grad2(int h, double x, double y) {
    double u = (h & 7) < 4 ? x : y, v = (h & 7) < 4 ? y : x;
    return (h & 1 ? -u : u) + (h & 2 ? -2 * v : 2 * v);
}
static inline double grad3(int h, double x, double y, double z) {
    h &= 15;
    double u = h < 8 ? x : y, v = h < 4 ? y : (h == 12 || h == 14 ? x : z);
    return (h & 1 ? -u : u) + (h & 2 ? -v : v);
}

static double noise1(double x) {
    int i = cell(x);
    double x0 = x - i, x1 = x0 - 1, t0 = 1 - x0 * x0, t1 = 1 - x1 * x1;
    t0 *= t0;
    t1 *= t1;
    double n = 0.395 * (t0 * t0 * grad1(perm(i), x0) + t1 * t1 * grad1(perm(i + 1), x1));
    return n * 0.5 + 0.5;
}

static inline double corner(double t, int h, double x, double y) {
    if(t < 0) return 0;
    t *= t;
    return t * t * grad2(h, x, y);
}
static double noise2(double x, double y) {
    const double F2 = 0.366025403, G2 = 0.211324865;
    double s = (x + y) * F2;
    int i = cell(x + s), j = cell(y + s);
    double t = (double)(i + j) * G2, x0 = x - (i - t), y0 = y - (j - t);
    int i1 = x0 > y0, j1 = !i1;
    double x1 = x0 - i1 + G2, y1 = y0 - j1 + G2, x2 = x0 - 1 + 2 * G2, y2 = y0 - 1 + 2 * G2;
    double n = corner(0.5 - x0 * x0 - y0 * y0, perm(i + perm(j)), x0, y0) +
               corner(0.5 - x1 * x1 - y1 * y1, perm(i + i1 + perm(j + j1)), x1, y1) +
               corner(0.5 - x2 * x2 - y2 * y2, perm(i + 1 + perm(j + 1)), x2, y2);
    return 45.23 * n * 0.5 + 0.5;
}

static double noise3(double x, double y, double z) {
    int i = cell(x), j = cell(y), k = cell(z);
    double fx = x - i, fy = y - j, fz = z - k, r = fade(fz), t = fade(fy), s = fade(fx), n[2];
    for(int a = 0; a < 2; a++) {
        double m[2];
        for(int b = 0; b < 2; b++) {
            double g0 = grad3(perm(i + a + perm(j + b + perm(k))), fx - a, fy - b, fz);
            double g1 = grad3(perm(i + a + perm(j + b + perm(k + 1))), fx - a, fy - b, fz - 1);
            m[b] = lerp(r, g0, g1);
        }
        n[a] = lerp(t, m[0], m[1]);
    }
    return 0.936 * lerp(s, n[0], n[1]) * 0.5 + 0.5;
}

#endif
