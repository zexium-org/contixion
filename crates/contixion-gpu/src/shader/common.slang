import ngpu_std;

// contixion compute pipeline, Slang port of the former shader.wgsl.
// Struct layouts (LayoutNode/Paint/LayoutRect/ClipRect/Cmd/GlyphRaw/Frame)
// are injected from Rust via gpu_struct! and layout-checked at shader
// creation; they are not redeclared here. Each entry point is a separate
// shader module (ngpu compiles cs_main only): common.slang + one entry file.

static const uint NONE = 0xffffffffu;
static const float AUTO = -1.0;
static const uint KIND_STACK = 1u;
static const uint KIND_CLIP = 4u;
static const uint ALIGN_CENTER = 1u;
static const uint ALIGN_END = 2u;
static const uint ALIGN_STRETCH = 3u;
static const uint JUSTIFY_CENTER = 1u;
static const uint JUSTIFY_END = 2u;
static const uint JUSTIFY_BETWEEN = 3u;
static const uint TILE = 16u;
static const uint SCAN_THREADS = 256u;
static const float OPAQUE = 0.999;
static const uint KIND_ATLAS = 1u;
static const uint KIND_IMAGE = 2u;
static const uint KIND_SEGMENT_DOWN = 3u;
static const uint KIND_SEGMENT_UP = 4u;
static const int IMAGE_TAPS = 4;
static const uint LANES = 64u;
static const uint MAX_GROUPS = 65535u;

float clampf(float v, float lo, float hi) {
    return min(max(v, lo), hi);
}

float base_main(BufRO<LayoutNode> nodes, Scattered<float2> natural, uint c, uint a) {
    float basis = nodes[c].basis;
    if (basis != AUTO) {
        return clampf(basis, nodes[c].min[a], nodes[c].max[a]);
    }
    return natural[c][a];
}

float main_size(BufRO<LayoutNode> nodes, Scattered<float2> natural, uint c, uint a,
                float free_space, float grow, float shrink_weight) {
    float base = base_main(nodes, natural, c, a);
    float s = base;
    if (free_space > 0.0 && grow > 0.0) {
        s = base + free_space * nodes[c].grow / grow;
    } else if (free_space < 0.0 && shrink_weight > 0.0) {
        s = base + free_space * (nodes[c].shrink * base) / shrink_weight;
    }
    return clampf(s, nodes[c].min[a], nodes[c].max[a]);
}

groupshared float lane_values[64];
groupshared float lane_steps[64];

float reduce_sum(uint t, float v) {
    lane_values[t] = v;
    GroupMemoryBarrierWithGroupSync();
    for (uint s = LANES / 2u; s > 0u; s = s >> 1u) {
        if (t < s) {
            lane_values[t] += lane_values[t + s];
        }
        GroupMemoryBarrierWithGroupSync();
    }
    float total = lane_values[0];
    GroupMemoryBarrierWithGroupSync();
    return total;
}

float reduce_max(uint t, float v) {
    lane_values[t] = v;
    GroupMemoryBarrierWithGroupSync();
    for (uint s = LANES / 2u; s > 0u; s = s >> 1u) {
        if (t < s) {
            lane_values[t] = max(lane_values[t], lane_values[t + s]);
        }
        GroupMemoryBarrierWithGroupSync();
    }
    float top = lane_values[0];
    GroupMemoryBarrierWithGroupSync();
    return top;
}

// Explicit size wins over the natural/view size, then clamp per axis.
float measure_axis(BufRO<LayoutNode> nodes, uint i, float natural, uint k) {
    float v = natural;
    if (nodes[i].size[k] != AUTO) {
        v = nodes[i].size[k];
    }
    return clampf(v, nodes[i].min[k], nodes[i].max[k]);
}

float4 paint_bounds(Scattered<LayoutRect> rects, BufRO<Paint> paints, uint i) {
    LayoutRect r = rects[i];
    float4 b = float4(r.x, r.y, r.x + r.width, r.y + r.height);
    if (paints[i].source >= KIND_SEGMENT_DOWN) {
        float reach = paints[i].shadow_spread * 0.5 + 1.0;
        return b + float4(-reach, -reach, reach, reach);
    }
    if (paints[i].shadow_color.w > 0.0) {
        float e = paints[i].shadow_spread + paints[i].shadow_blur;
        float ox = paints[i].shadow_offset.x;
        float oy = paints[i].shadow_offset.y;
        b.x = min(b.x, r.x + ox - e);
        b.y = min(b.y, r.y + oy - e);
        b.z = max(b.z, r.x + r.width + ox + e);
        b.w = max(b.w, r.y + r.height + oy + e);
    }
    return b;
}

int4 tile_range(Scattered<Cmd> cmds, Frame frame, uint ci) {
    float4 b = cmds[ci].bounds;
    if (!(b.z > b.x && b.w > b.y)) {
        return int4(0, 0, 0, 0);
    }
    float t = float(TILE);
    return int4(
        max(int(floor(b.x / t)), 0),
        max(int(floor(b.y / t)), 0),
        min(int(ceil(b.z / t)), int(frame.tiles_x)),
        min(int(ceil(b.w / t)), int(frame.tiles_y)));
}

uint tile_len(Scattered<uint> tile_start, Scattered<Interlocked<uint>> tile_count,
              Frame frame, uint t) {
    uint start = tile_start[t];
    uint room = start < frame.list_capacity ? frame.list_capacity - start : 0u;
    // A tile holds each cmd at most once; capping by cmd_count keeps a
    // corrupt count from turning bin_sort/raster into a GPU timeout.
    return min(min(InterlockedLoad(tile_count[t]), room), frame.cmd_count);
}
