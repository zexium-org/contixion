
[ngpu_compute]
[numthreads(64, 1, 1)]
void cs_main(BufRO<LayoutNode> nodes, BufRO<Paint> paints, Scattered<LayoutRect> rects,
             Scattered<ClipRect> clips, Frame frame, ThreadId gid) {
    uint i = gid.x;
    if (i >= frame.node_count) {
        return;
    }
    float4 c = float4(0.0, 0.0, frame.view_w, frame.view_h);
    uint p = nodes[i].parent_index;
    // Depth is bounded by node_count in a valid tree; the bound also
    // stops a corrupt parent chain from looping forever on the GPU.
    for (uint depth = 0u; depth < frame.node_count && p != NONE && p < frame.node_count;
         depth++) {
        if (nodes[p].kind == KIND_CLIP) {
            LayoutRect r = rects[p];
            c.x = max(c.x, r.x);
            c.y = max(c.y, r.y);
            c.z = min(c.z, r.x + r.width);
            c.w = min(c.w, r.y + r.height);
        }
        p = nodes[p].parent_index;
    }
    float4 b = paint_bounds(rects, paints, i);
    bool visible = min(b.z, c.z) > max(b.x, c.x) && min(b.w, c.w) > max(b.y, c.y);
    ClipRect out_clip;
    out_clip.x0 = c.x;
    out_clip.y0 = c.y;
    out_clip.x1 = c.z;
    out_clip.y1 = c.w;
    out_clip.visible = visible ? 1u : 0u;
    clips[i] = out_clip;
}
