
[ngpu_compute]
[numthreads(64, 1, 1)]
void cs_main(Scattered<Cmd> cmds, BufRO<GlyphRaw> glyphs, BufRO<float4> glyph_clips,
             Frame frame, ThreadId gid) {
    uint i = gid.y * (MAX_GROUPS * 64u) + gid.x;
    if (i >= frame.glyph_count) {
        return;
    }
    GlyphRaw g = glyphs[i];
    float4 quad = float4(
        g.origin.x,
        g.origin.y,
        g.origin.x + float(g.size & 0xffffu),
        g.origin.y + float(g.size >> 16u));
    float4 cl = glyph_clips[g.clip];
    float4 bounds = float4(max(quad.x, cl.x), max(quad.y, cl.y),
                           min(quad.z, cl.z), min(quad.w, cl.w));
    float4 color = float4(
        float(g.color & 0xffu),
        float((g.color >> 8u) & 0xffu),
        float((g.color >> 16u) & 0xffu),
        float((g.color >> 24u) & 0xffu)) / 255.0;
    float4 zero = float4(0.0, 0.0, 0.0, 0.0);
    Cmd cmd;
    cmd.bounds = bounds;
    cmd.rect = quad;
    cmd.clip = cl;
    cmd.border = float4(float(g.atlas & 0xffffu), float(g.atlas >> 16u), 0.0, 0.0);
    cmd.radius = zero;
    cmd.fill = color;
    cmd.fill_end = color;
    cmd.border_color = zero;
    cmd.shadow_color = zero;
    cmd.shadow = zero;
    cmd.gradient = float4(0.0, 0.0, 0.0, float(KIND_ATLAS));
    cmds[g.dest] = cmd;
}
