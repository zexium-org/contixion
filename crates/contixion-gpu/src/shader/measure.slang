
// measure: one workgroup per node, deepest level first (host dispatch order).
// The level range is push words, so one Frame buffer serves every level.
[ngpu_compute]
[numthreads(64, 1, 1)]
void cs_main(BufRO<LayoutNode> nodes, BufRO<uint> order, BufRO<uint> children,
             Scattered<float2> natural, Frame frame, uint level_start, uint level_count,
             GroupId wg, GroupThreadId gt) {
    uint t = gt.x;
    uint idx = wg.y * MAX_GROUPS + wg.x;
    if (idx >= level_count) {
        return;
    }
    uint i = order[level_start + idx];
    uint start = nodes[i].child_start;
    uint count = nodes[i].child_count;
    uint chunk = (count + LANES - 1u) / LANES;
    uint lo = min(t * chunk, count);
    uint hi = min(lo + chunk, count);
    float2 content = float2(0.0, 0.0);
    if (count == 0u) {
    } else if (nodes[i].kind == KIND_STACK) {
        uint a = nodes[i].axis;
        uint b = 1u - a;
        float sum = 0.0;
        float cross = 0.0;
        for (uint k = lo; k < hi; k++) {
            uint c = children[start + k];
            sum += base_main(nodes, natural, c, a) + nodes[c].margin[a] + nodes[c].margin[a + 2u];
            cross = max(cross, natural[c][b] + nodes[c].margin[b] + nodes[c].margin[b + 2u]);
        }
        float total = reduce_sum(t, sum);
        float cross_max = reduce_max(t, cross);
        float main = count > 0u ? total + nodes[i].gap * (float(count) - 1.0) : 0.0;
        content = a == 0u ? float2(main, cross_max) : float2(cross_max, main);
    } else {
        float2 mx = float2(0.0, 0.0);
        for (uint k = lo; k < hi; k++) {
            uint c = children[start + k];
            mx.x = max(mx.x, natural[c].x + nodes[c].margin[0] + nodes[c].margin[2]);
            mx.y = max(mx.y, natural[c].y + nodes[c].margin[1] + nodes[c].margin[3]);
        }
        content = float2(reduce_max(t, mx.x), reduce_max(t, mx.y));
    }
    float2 pad = float2(
        nodes[i].padding[0] + nodes[i].padding[2] + nodes[i].border[0] + nodes[i].border[2],
        nodes[i].padding[1] + nodes[i].padding[3] + nodes[i].border[1] + nodes[i].border[3]);
    float2 result = float2(
        measure_axis(nodes, i, content.x + pad.x, 0u),
        measure_axis(nodes, i, content.y + pad.y, 1u));
    if (t == 0u) {
        natural[i] = result;
    }
}
