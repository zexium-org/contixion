
// place: one workgroup per node, shallowest level first (host dispatch order).
// The level range is push words, so one Frame buffer serves every level.
[ngpu_compute]
[numthreads(64, 1, 1)]
void cs_main(BufRO<LayoutNode> nodes, BufRO<uint> order, BufRO<uint> children,
             Scattered<float2> natural, Scattered<LayoutRect> rects, Frame frame,
             uint level_start, uint level_count, GroupId wg, GroupThreadId gt) {
    uint t = gt.x;
    uint idx = wg.y * MAX_GROUPS + wg.x;
    if (idx >= level_count) {
        return;
    }
    uint i = order[level_start + idx];
    LayoutRect r;
    if (nodes[i].parent_index == NONE) {
        float2 view = float2(frame.view_w, frame.view_h);
        float2 size = float2(
            measure_axis(nodes, i, view.x, 0u),
            measure_axis(nodes, i, view.y, 1u));
        r.x = 0.0;
        r.y = 0.0;
        r.width = size.x;
        r.height = size.y;
        if (t == 0u) {
            rects[i] = r;
        }
    } else {
        r = rects[i];
    }
    float ix = r.x + nodes[i].padding[0] + nodes[i].border[0];
    float iy = r.y + nodes[i].padding[1] + nodes[i].border[1];
    float iw = max(r.width - (nodes[i].padding[0] + nodes[i].padding[2] + nodes[i].border[0] + nodes[i].border[2]), 0.0);
    float ih = max(r.height - (nodes[i].padding[1] + nodes[i].padding[3] + nodes[i].border[1] + nodes[i].border[3]), 0.0);

    uint start = nodes[i].child_start;
    uint count = nodes[i].child_count;
    uint chunk = (count + LANES - 1u) / LANES;
    uint lo = min(t * chunk, count);
    uint hi = min(lo + chunk, count);

    if (count == 0u) {
        return;
    }
    if (nodes[i].kind != KIND_STACK) {
        float sx = 0.0;
        float sy = 0.0;
        if (nodes[i].kind == KIND_CLIP) {
            sx = nodes[i].scroll.x;
            sy = nodes[i].scroll.y;
        }
        for (uint k = lo; k < hi; k++) {
            uint c = children[start + k];
            LayoutRect cr;
            cr.x = (ix - sx) + nodes[c].margin[0];
            cr.y = (iy - sy) + nodes[c].margin[1];
            cr.width = natural[c].x;
            cr.height = natural[c].y;
            // Same as place.rs: only `align: Stretch` expands children with unspecified size.
            if (nodes[i].align == ALIGN_STRETCH && nodes[c].size[0] == AUTO) {
                cr.width = clampf(max(iw - nodes[c].margin[0] - nodes[c].margin[2], 0.0),
                                  nodes[c].min[0], nodes[c].max[0]);
            }
            if (nodes[i].align == ALIGN_STRETCH && nodes[c].size[1] == AUTO) {
                cr.height = clampf(max(ih - nodes[c].margin[1] - nodes[c].margin[3], 0.0),
                                   nodes[c].min[1], nodes[c].max[1]);
            }
            rects[c] = cr;
        }
        return;
    }

    uint a = nodes[i].axis;
    uint b = 1u - a;
    float2 origin = float2(ix, iy);
    float2 inner = float2(iw, ih);
    float sum_l = 0.0;
    float grow_l = 0.0;
    float weight_l = 0.0;
    for (uint k = lo; k < hi; k++) {
        uint c = children[start + k];
        float base = base_main(nodes, natural, c, a);
        sum_l += base + nodes[c].margin[a] + nodes[c].margin[a + 2u];
        grow_l += nodes[c].grow;
        weight_l += nodes[c].shrink * base;
    }
    float sum = reduce_sum(t, sum_l);
    float grow = reduce_sum(t, grow_l);
    float shrink_weight = reduce_sum(t, weight_l);
    float gaps = 0.0;
    if (count > 0u) {
        gaps = nodes[i].gap * (float(count) - 1.0);
    }
    float free_space = inner[a] - sum - gaps;

    float used_l = 0.0;
    for (uint k = lo; k < hi; k++) {
        uint c = children[start + k];
        used_l += main_size(nodes, natural, c, a, free_space, grow, shrink_weight)
            + nodes[c].margin[a] + nodes[c].margin[a + 2u];
    }
    float used = reduce_sum(t, used_l);
    float leftover = max(inner[a] - used - gaps, 0.0);
    float first = 0.0;
    float extra = 0.0;
    uint justify = nodes[i].justify;
    if (justify == JUSTIFY_CENTER) {
        first = leftover / 2.0;
    } else if (justify == JUSTIFY_END) {
        first = leftover;
    } else if (justify == JUSTIFY_BETWEEN && count > 1u) {
        extra = leftover / (float(count) - 1.0);
    }

    float step_l = 0.0;
    for (uint k = lo; k < hi; k++) {
        uint c = children[start + k];
        step_l += nodes[c].margin[a]
            + main_size(nodes, natural, c, a, free_space, grow, shrink_weight)
            + nodes[c].margin[a + 2u] + nodes[i].gap + extra;
    }
    lane_steps[t] = step_l;
    GroupMemoryBarrierWithGroupSync();
    float pos = first;
    for (uint u = 0u; u < t; u++) {
        pos += lane_steps[u];
    }

    for (uint k = lo; k < hi; k++) {
        uint c = children[start + k];
        float s = main_size(nodes, natural, c, a, free_space, grow, shrink_weight);
        float m0 = nodes[c].margin[a];
        float m1 = nodes[c].margin[a + 2u];
        float c0 = nodes[c].margin[b];
        float c1 = nodes[c].margin[b + 2u];
        float avail = max(inner[b] - c0 - c1, 0.0);
        float cross = natural[c][b];
        if (nodes[i].align == ALIGN_STRETCH && nodes[c].size[b] == AUTO) {
            cross = clampf(avail, nodes[c].min[b], nodes[c].max[b]);
        }
        float room = max(inner[b] - (cross + c0 + c1), 0.0);
        float offset = 0.0;
        if (nodes[i].align == ALIGN_CENTER) {
            offset = room / 2.0;
        } else if (nodes[i].align == ALIGN_END) {
            offset = room;
        }
        float main_pos = origin[a] + pos + m0;
        float cross_pos = origin[b] + offset + c0;
        LayoutRect cr;
        if (a == 0u) {
            cr.x = main_pos;
            cr.y = cross_pos;
            cr.width = s;
            cr.height = cross;
        } else {
            cr.x = cross_pos;
            cr.y = main_pos;
            cr.width = cross;
            cr.height = s;
        }
        rects[c] = cr;
        pos += m0 + s + m1 + nodes[i].gap + extra;
    }
}
