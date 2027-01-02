
[ngpu_compute]
[numthreads(64, 1, 1)]
void cs_main(BufRO<LayoutNode> nodes, BufRO<Paint> paints, Scattered<LayoutRect> rects,
             Scattered<ClipRect> clips, Scattered<Cmd> cmds, BufRO<uint> slots,
             Frame frame, ThreadId gid) {
    uint i = gid.x;
    if (i >= frame.node_count) {
        return;
    }
    LayoutRect r = rects[i];
    ClipRect cl = clips[i];
    float4 b = paint_bounds(rects, paints, i);
    float4 bounds = float4(0.0, 0.0, 0.0, 0.0);
    // A paint that cannot contribute any pixel (transparent fill/gradient/image,
    // no visible border, no shadow) keeps empty bounds, so binning gives it no
    // tile entries and raster never shades it. Layout-only containers are the
    // common case. NaN alphas compare false and stay visible.
    Paint p = paints[i];
    float4 bw = nodes[i].border;
    bool paints_anything = p.fill.w > 0.0 || p.fill_end.w > 0.0
        || (bw.x + bw.y + bw.z + bw.w > 0.0 && p.border_color.w > 0.0)
        || p.shadow_color.w > 0.0;
    if (cl.visible != 0u && paints_anything) {
        bounds = float4(max(b.x, cl.x0), max(b.y, cl.y0), min(b.z, cl.x1), min(b.w, cl.y1));
    }
    float half_min = 0.5 * min(r.width, r.height);
    float4 rad = paints[i].corner_radius;
    float4 rad_clamped = max(min(rad, float4(half_min)), float4(0.0));
    float2 dir = float2(cos(paints[i].gradient_angle), sin(paints[i].gradient_angle));
    float span = abs(r.width * dir.x) + abs(r.height * dir.y);
    Cmd cmd;
    cmd.bounds = bounds;
    cmd.rect = float4(r.x, r.y, r.x + r.width, r.y + r.height);
    cmd.clip = float4(cl.x0, cl.y0, cl.x1, cl.y1);
    cmd.border = nodes[i].border;
    cmd.radius = rad_clamped;
    cmd.fill = paints[i].fill;
    cmd.fill_end = paints[i].fill_end;
    cmd.border_color = paints[i].border_color;
    cmd.shadow_color = paints[i].shadow_color;
    cmd.shadow = float4(paints[i].shadow_offset.x, paints[i].shadow_offset.y,
                        paints[i].shadow_blur, paints[i].shadow_spread);
    cmd.gradient = float4(dir.x, dir.y, span, float(paints[i].source));
    cmds[slots[i]] = cmd;
}
