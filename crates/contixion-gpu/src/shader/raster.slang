
float coverage(float d) {
    return clamp(0.5 - d, 0.0, 1.0);
}

float box_coverage(float2 p, float4 clip) {
    float x = clamp(min(p.x + 0.5, clip.z) - max(p.x - 0.5, clip.x), 0.0, 1.0);
    float y = clamp(min(p.y + 0.5, clip.w) - max(p.y - 0.5, clip.y), 0.0, 1.0);
    return x * y;
}

float round_rect_distance(float2 p, float2 lo, float2 hi, float4 r) {
    float2 center = (lo + hi) * 0.5;
    float2 half = (hi - lo) * 0.5;
    bool right = p.x >= center.x;
    bool bottom = p.y >= center.y;
    float top_r = right ? r.y : r.x;
    float bottom_r = right ? r.z : r.w;
    float rad = bottom ? bottom_r : top_r;
    float2 q = abs(p - center) - half + float2(rad);
    return length(max(q, float2(0.0))) + min(max(q.x, q.y), 0.0) - rad;
}

float4 under(float4 acc, float3 rgb, float a) {
    return acc + float4(rgb * a, a) * (1.0 - acc.w);
}

float4 shade_glyph(Scattered<Cmd> cmds, Interpolated<float> atlas, uint ci,
                   float2 p, float4 acc) {
    Cmd c = cmds[ci];
    float4 b = c.bounds;
    if (p.x + 0.5 <= b.x || p.x - 0.5 >= b.z || p.y + 0.5 <= b.y || p.y - 0.5 >= b.w) {
        return acc;
    }
    float2 pixel = floor(p);
    float cov = 0.0;
    int2 q = int2(pixel) - int2(int(c.rect.x), int(c.rect.y));
    if (q.x >= 0 && q.y >= 0 && float(q.x) < c.rect.z - c.rect.x
            && float(q.y) < c.rect.w - c.rect.y) {
        cov = atlas.Load(int3(int(c.border.x), int(c.border.y), 0) + int3(q, 0));
    }
    return under(acc, c.fill.rgb, c.fill.a * cov * box_coverage(p, c.clip));
}

float4 shade(Scattered<Cmd> cmds, Interpolated<float> atlas, uint ci,
             float2 p, float4 acc_in) {
    Cmd c = cmds[ci];
    if (uint(c.gradient.w) == KIND_ATLAS) {
        return shade_glyph(cmds, atlas, ci, p, acc_in);
    }
    float4 b = c.bounds;
    if (p.x + 0.5 <= b.x || p.x - 0.5 >= b.z || p.y + 0.5 <= b.y || p.y - 0.5 >= b.w) {
        return acc_in;
    }
    float4 acc = acc_in;
    float clip_cov = box_coverage(p, c.clip);
    float2 lo = float2(c.rect.x, c.rect.y);
    float2 hi = float2(c.rect.z, c.rect.w);
    float4 rad = c.radius;

    if (p.x > lo.x - 0.5 && p.x < hi.x + 0.5 && p.y > lo.y - 0.5 && p.y < hi.y + 0.5) {
        float outer = coverage(round_rect_distance(p, lo, hi, rad)) * clip_cov;

        float4 bw = c.border;
        if (bw.x + bw.y + bw.z + bw.w > 0.0 && c.border_color.w > 0.0) {
            float2 ilo = lo + float2(bw.x, bw.y);
            float2 ihi = hi - float2(bw.z, bw.w);
            float4 irad = max(
                rad - float4(max(bw.x, bw.y), max(bw.y, bw.z),
                             max(bw.z, bw.w), max(bw.w, bw.x)),
                float4(0.0));
            float inner = 0.0;
            if (ihi.x > ilo.x && ihi.y > ilo.y) {
                inner = coverage(round_rect_distance(p, ilo, ihi, irad));
            }
            acc = under(acc, c.border_color.rgb,
                        c.border_color.w * outer * (1.0 - inner));
        }

        float2 center = (lo + hi) * 0.5;
        float2 dir = float2(c.gradient.x, c.gradient.y);
        float span = c.gradient.z;
        float t = 0.5;
        if (span > 0.0) {
            t = clamp(dot(p - center, dir) / span + 0.5, 0.0, 1.0);
        }
        float4 fill = lerp(c.fill, c.fill_end, t);
        acc = under(acc, fill.rgb, fill.a * outer);
    }

    if (c.shadow_color.w > 0.0 && acc.w < OPAQUE) {
        float spread = c.shadow.w;
        float blur = c.shadow.z;
        float2 offset = float2(c.shadow.x, c.shadow.y);
        float d = round_rect_distance(
            p,
            lo + offset - float2(spread),
            hi + offset + float2(spread),
            max(rad + float4(spread), float4(0.0)));
        float a = coverage(d);
        if (blur > 0.0) {
            a = 1.0 - smoothstep(-blur, blur, d);
        }
        acc = under(acc, c.shadow_color.rgb, c.shadow_color.w * a * clip_cov);
    }
    return acc;
}

// raster: one workgroup per 16x16 tile, one thread per pixel,
// front-to-back with early-out at opaque.
[ngpu_compute]
[numthreads(16, 16, 1)]
void cs_main(Scattered<Cmd> cmds, Scattered<Interlocked<uint>> tile_count,
             Scattered<uint> tile_start, Scattered<uint> tile_list,
             DirectSpatial<float4> output, Interpolated<float> atlas,
             Frame frame, GroupId wg, GroupThreadId gt) {
    uint t = wg.y * frame.tiles_x + wg.x;
    uint px = wg.x * TILE + gt.x;
    uint py = wg.y * TILE + gt.y;
    float2 p = float2(float(px) + 0.5, float(py) + 0.5);
    uint start = tile_start[t];
    uint len = tile_len(tile_start, tile_count, frame, t);
    float4 acc = float4(0.0);
    for (uint k = len; k > 0u; k--) {
        acc = shade(cmds, atlas, tile_list[start + k - 1u], p, acc);
        if (acc.w >= OPAQUE) {
            break;
        }
    }
    if (float(px) < frame.view_w && float(py) < frame.view_h) {
        output[uint2(px, py)] = acc;
    }
}
