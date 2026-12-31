// scenes/geometry.lua を openwallpaper に移したもの。同じ表・同じ式で、同じ絵を描く。
#include <math.h>
#include "shapes.h"

// x, y, vx, vy（位置は画面に対する割合、左下が原点）
static const double POINTS[][4] = {
    { 0.4521, 0.2335, 0.4214, -0.1514 },
    { 0.2841, 0.7846, -0.2330, 0.1284 },
    { 0.4631, 0.9342, -0.4066, -0.2867 },
    { 0.7593, 0.0287, 0.1930, -0.4020 },
    { 0.5704, 0.7261, -0.3402, -0.2750 },
    { 0.6622, 0.8031, 0.2587, -0.2653 },
    { 0.4576, 0.1296, 0.0323, 0.1453 },
    { 0.6786, 0.1651, -0.1203, 0.2701 },
    { 0.9199, 0.4781, 0.3645, -0.0088 },
    { 0.4362, 0.6022, -0.1309, -0.2480 },
    { 0.9031, 0.7331, 0.1972, -0.0772 },
    { 0.4552, 0.2006, -0.2630, -0.4723 },
    { 0.9417, 0.8798, -0.4785, 0.2274 },
    { 0.5777, 0.5455, -0.4600, 0.3607 },
    { 0.2795, 0.7037, -0.4231, 0.0087 },
    { 0.7381, 0.2606, -0.3674, -0.1796 },
    { 0.5895, 0.3950, 0.3596, -0.1261 },
    { 0.6261, 0.6645, 0.1230, 0.4439 },
    { 0.0246, 0.8942, 0.2633, -0.2479 },
    { 0.8164, 0.6391, 0.1028, 0.0398 },
    { 0.4154, 0.6453, -0.4880, -0.4725 },
    { 0.9958, 0.3110, -0.2838, 0.1489 },
    { 0.0872, 0.5278, -0.1503, -0.2048 },
    { 0.3242, 0.1147, 0.0931, 0.3691 },
    { 0.6757, 0.0969, 0.4285, -0.4606 },
};
enum { N = sizeof(POINTS) / sizeof(POINTS[0]), MAX_LINES = 5 };
static double t;

__attribute__((export_name("init"))) void init() { shapes_init(); }

__attribute__((export_name("update"))) void update(float delta) {
    uint32_t w, h;
    ow_get_screen_size(&w, &h);
    t += delta;
    double thresh = 0.6 * h, step = t * 2.0 / h, xs[N], ys[N];
    for(int i = 0; i < N; i++) {
        double x = POINTS[i][0] + POINTS[i][2] * step, y = POINTS[i][1] + POINTS[i][3] * step;
        xs[i] = (x - floor(x)) * w;
        ys[i] = (1 - (y - floor(y))) * h;
    }
    shape_count = 0;
    for(int i = 0; i < N; i++) {
        premultiply(capsule(xs[i], ys[i], xs[i], ys[i], 1.8f)->color, 0.773f, 0.784f, 0.776f, 0.5f, ADD);
        for(int j = i + 1, count = 0; j < N && count < MAX_LINES; j++) {
            double dx = xs[i] - xs[j], dy = ys[i] - ys[j], d = sqrt(dx * dx + dy * dy);
            if(d >= thresh) continue;
            premultiply(capsule(xs[i], ys[i], xs[j], ys[j], 0.6f)->color, 0.773f, 0.784f, 0.776f,
                (float)((1 - d / thresh) * 0.5), ADD);
            count++;
        }
    }
    shapes_upload();
    ow_begin_render_pass(&(ow_render_pass_info){.clear_color = true, .clear_color_rgba = {0.039f, 0.039f, 0.039f, 1}});
    shapes_draw(w, h);
    ow_end_render_pass();
}
