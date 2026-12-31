// examples/tree.lua を openwallpaper に移したもの。同じ式で、同じ形の木を描く。
// カーソルの方へなびく処理は省いた（計測中はカーソルが壁紙の上になく、Lua 版でも動かない）。
#include <math.h>
#include "noise.h"
#include "shapes.h"

enum { DEPTH = 10 };
static const double SPREAD = 0.36, SHRINK = 0.76, SEED = 50;
static double t, trunk;
static ow_pipeline_id sky_pipeline;

// 変換は、原点 (x, y)・上（-y）の向きの (sin, cos)・倍率で持つ（回転と等倍の拡大しか使わないため）。
static void branch(int depth, int i, double x, double y, double angle, double scale) {
    double len = trunk * scale, tx = x + sin(angle) * len, ty = y - cos(angle) * len;
    premultiply(capsule(x, y, tx, ty, 0.11 * len / 2)->color, 0.12f, 0.10f, 0.20f, 1, ALPHA);
    if(depth == DEPTH) {
        double k = noise2(i * 0.37, SEED);
        double r = len * (0.35 + 0.35 * noise2(i, t * 0.6));
        premultiply(capsule(tx, ty, tx, ty, r)->color, 1, 0.4 + 0.4 * k, 0.6 + 0.3 * (1 - k), 0.34f, ADD);
        return;
    }
    double sway = (noise3(i * 0.11, t * 0.35, SEED) - 0.5) * 0.25 * depth / DEPTH;
    for(int side = -1; side <= 1; side += 2) {
        int c = i * 2 + (side + 1) / 2;
        double a = angle + side * SPREAD * (0.6 + 0.9 * noise2(c * 0.71, SEED)) + sway;
        branch(depth + 1, c, tx, ty, a, scale * SHRINK * (0.85 + 0.3 * noise2(c * 0.53, SEED + 3)));
    }
}

__attribute__((export_name("init"))) void init() {
    shapes_init();
    sky_pipeline = ow_create_pipeline(&(ow_pipeline_info){
        .vertex_shader = util_create_vertex_shader_from_file("sky.vert.spv"),
        .fragment_shader = util_create_fragment_shader_from_file("sky.frag.spv"),
        .topology = OW_TOPOLOGY_TRIANGLES,
    });
}

__attribute__((export_name("update"))) void update(float delta) {
    uint32_t w, h;
    ow_get_screen_size(&w, &h);
    t += delta;
    shape_count = 0;
    // 木の後ろの光
    shape* glow = ellipse(w * 0.5, h * 0.55, h * 0.6, h * 0.6);
    premultiply(glow->color, 0.55f, 0.35f, 0.65f, 0.35f, ALPHA);
    premultiply(glow->color2, 0.2f, 0.2f, 0.4f, 0, ALPHA);
    // 地面
    shape* ground = ellipse(w * 0.5, h * 1.08, w * 0.7, h * 0.2);
    premultiply(ground->color, 0.07f, 0.07f, 0.14f, 1, ALPHA);
    premultiply(ground->color2, 0.07f, 0.07f, 0.14f, 1, ALPHA);
    trunk = h * 0.19;
    branch(1, 1, w * 0.5, h * 0.94, (noise2(t * 0.2, SEED) - 0.5) * 0.06, 1);
    shapes_upload();
    ow_begin_render_pass(&(ow_render_pass_info){0});
    ow_render_geometry(sky_pipeline, &(ow_bindings_info){0}, 0, 3, 1);
    shapes_draw(w, h);
    ow_end_render_pass();
}
