// 端の丸い線・円・楕円を、1 図形 1 つの四角形（インスタンス描画）で描く。塗り方は moonshade と同じ、
// 図形の縁までの距離によるアンチエイリアス。色はアルファを掛けた形で渡し、加算の図形はアルファを 0 にする。
#ifndef SHAPES_H
#define SHAPES_H

#include "openwallpaper.h"
#include "util.h"

enum { CAPSULE, ELLIPSE };
enum { ALPHA, ADD };

typedef struct {
    float a[2], b[2];     // 線の両端。楕円は中心と半径
    float radius;         // 線の太さの半分
    uint32_t kind;
    uint8_t color[4];
    uint8_t color2[4];    // 楕円の縁の色（放射状のグラデーション）
} shape;

#define MAX_SHAPES 4096
static shape shapes[MAX_SHAPES];
static uint32_t shape_count;
static ow_vertex_buffer_id shape_buffer;
static ow_pipeline_id shape_pipeline;

static void premultiply(uint8_t* out, float r, float g, float b, float a, int blend) {
    out[0] = (uint8_t)(r * a * 255 + 0.5f);
    out[1] = (uint8_t)(g * a * 255 + 0.5f);
    out[2] = (uint8_t)(b * a * 255 + 0.5f);
    out[3] = blend == ADD ? 0 : (uint8_t)(a * 255 + 0.5f);
}

static shape* capsule(float ax, float ay, float bx, float by, float radius) {
    shape* s = &shapes[shape_count++];
    *s = (shape){.a = {ax, ay}, .b = {bx, by}, .radius = radius, .kind = CAPSULE};
    return s;
}
static shape* ellipse(float x, float y, float rx, float ry) {
    shape* s = &shapes[shape_count++];
    *s = (shape){.a = {x, y}, .b = {rx, ry}, .kind = ELLIPSE};
    return s;
}

static void shapes_init(void) {
    shape_buffer = ow_create_vertex_buffer(sizeof(shapes));
    shape_pipeline = ow_create_pipeline(&(ow_pipeline_info){
        .vertex_bindings = &(ow_vertex_binding_info){.slot = 0, .stride = sizeof(shape), .per_instance = true},
        .vertex_bindings_count = 1,
        .vertex_attributes =
            (ow_vertex_attribute[]){
                {.location = 0, .type = OW_ATTRIBUTE_FLOAT4, .offset = offsetof(shape, a)},
                {.location = 1, .type = OW_ATTRIBUTE_FLOAT, .offset = offsetof(shape, radius)},
                {.location = 2, .type = OW_ATTRIBUTE_UINT, .offset = offsetof(shape, kind)},
                // OW_ATTRIBUTE_UBYTE4_NORM は、本体（e854dbb）で符号付きの形式として読まれて色が変わるので、
                // 整数で渡して頂点シェーダーで戻す。
                {.location = 3, .type = OW_ATTRIBUTE_UINT, .offset = offsetof(shape, color)},
                {.location = 4, .type = OW_ATTRIBUTE_UINT, .offset = offsetof(shape, color2)},
            },
        .vertex_attributes_count = 5,
        .vertex_shader = util_create_vertex_shader_from_file("shape.vert.spv"),
        .fragment_shader = util_create_fragment_shader_from_file("shape.frag.spv"),
        .blend_mode = {true, OW_BLENDFACTOR_ONE, OW_BLENDFACTOR_ONE_MINUS_SRC_ALPHA, OW_BLENDOP_ADD,
            OW_BLENDFACTOR_ONE, OW_BLENDFACTOR_ONE_MINUS_SRC_ALPHA, OW_BLENDOP_ADD},
        .topology = OW_TOPOLOGY_TRIANGLES_STRIP,
    });
}

static void shapes_upload(void) {
    ow_begin_copy_pass();
    ow_update_vertex_buffer(shape_buffer, 0, shapes, shape_count * sizeof(shape));
    ow_end_copy_pass();
}
static void shapes_draw(float w, float h) {
    float size[2] = {w, h};
    ow_push_vertex_uniform_data(0, size, sizeof(size));
    ow_render_geometry(
        shape_pipeline, &(ow_bindings_info){.vertex_buffers = &shape_buffer, .vertex_buffers_count = 1}, 0, 4, shape_count);
}

#endif
