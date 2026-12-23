
const NONE: u32 = 0xffffffffu;
const AUTO: f32 = -1.0;
const KIND_STACK: u32 = 1u;
const KIND_CLIP: u32 = 4u;
const ALIGN_CENTER: u32 = 1u;
const ALIGN_END: u32 = 2u;
const ALIGN_STRETCH: u32 = 3u;
const JUSTIFY_CENTER: u32 = 1u;
const JUSTIFY_END: u32 = 2u;
const JUSTIFY_BETWEEN: u32 = 3u;
const TILE: u32 = 16u;
const SCAN_THREADS: u32 = 256u;
const OPAQUE: f32 = 0.999;
const KIND_ATLAS: u32 = 1u;

struct Frame {
    view_w: f32,
    view_h: f32,
    node_count: u32,
    tiles_x: u32,
    tiles_y: u32,
    list_capacity: u32,
    level_start: u32,
    level_count: u32,
    cmd_count: u32,
    glyph_count: u32,
}

struct Node {
    parent: u32,
    child_start: u32,
    child_count: u32,
    kind: u32,
    size: array<f32, 2>,
    size_min: array<f32, 2>,
    size_max: array<f32, 2>,
    padding: array<f32, 4>,
    margin: array<f32, 4>,
    border: array<f32, 4>,
    gap: f32,
    axis: u32,
    align_items: u32,
    justify_content: u32,
    grow: f32,
    shrink: f32,
    basis: f32,
    scroll: array<f32, 2>,
}

struct Paint {
    fill: array<f32, 4>,
    fill_end: array<f32, 4>,
    border_color: array<f32, 4>,
    shadow_color: array<f32, 4>,
    corner_radius: array<f32, 4>,
    shadow_offset: array<f32, 2>,
    shadow_blur: f32,
    shadow_spread: f32,
    gradient_angle: f32,
}

struct Rect {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

struct Clip {
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
    visible: u32,
}

struct Cmd {
    bounds: array<f32, 4>,
    rect: array<f32, 4>,
    clip: array<f32, 4>,
    border: array<f32, 4>,
    radius: array<f32, 4>,
    fill: array<f32, 4>,
    fill_end: array<f32, 4>,
    border_color: array<f32, 4>,
    shadow_color: array<f32, 4>,
    shadow: array<f32, 4>,
    gradient: array<f32, 4>,
}

struct GlyphRaw {
    x: f32,
    y: f32,
    size: u32,
    atlas: u32,
    color: u32,
    clip: u32,
    dest: u32,
}

@group(0) @binding(0) var<uniform> frame: Frame;
@group(0) @binding(1) var<storage, read> nodes: array<Node>;
@group(0) @binding(2) var<storage, read> paints: array<Paint>;
@group(0) @binding(3) var<storage, read> order: array<u32>;
@group(0) @binding(4) var<storage, read_write> natural: array<vec2<f32>>;
@group(0) @binding(5) var<storage, read_write> rects: array<Rect>;
@group(0) @binding(6) var<storage, read_write> clips: array<Clip>;
@group(0) @binding(7) var<storage, read_write> cmds: array<Cmd>;
@group(0) @binding(8) var<storage, read_write> tile_count: array<atomic<u32>>;
@group(0) @binding(9) var<storage, read_write> tile_start: array<u32>;
@group(0) @binding(10) var<storage, read_write> tile_list: array<u32>;
@group(0) @binding(11) var<storage, read_write> stats: array<atomic<u32>>;
@group(0) @binding(13) var<storage, read> children: array<u32>;
@group(0) @binding(12) var output_image: texture_storage_2d<rgba8unorm, write>;
@group(0) @binding(14) var atlas: texture_2d<f32>;
@group(0) @binding(16) var<storage, read> slots: array<u32>;
@group(0) @binding(17) var<storage, read> glyphs: array<GlyphRaw>;
@group(0) @binding(18) var<storage, read> glyph_clips: array<vec4<f32>>;

fn clampf(v: f32, lo: f32, hi: f32) -> f32 {
    return min(max(v, lo), hi);
}

fn v4(a: array<f32, 4>) -> vec4<f32> {
    return vec4<f32>(a[0], a[1], a[2], a[3]);
}

fn base_main(c: u32, a: u32) -> f32 {
    let basis = nodes[c].basis;
    if (basis != AUTO) {
        return clampf(basis, nodes[c].size_min[a], nodes[c].size_max[a]);
    }
    return natural[c][a];
}

fn main_size(c: u32, a: u32, free_space: f32, grow: f32, shrink_weight: f32) -> f32 {
    let base = base_main(c, a);
    var s = base;
    if (free_space > 0.0 && grow > 0.0) {
        s = base + free_space * nodes[c].grow / grow;
    } else if (free_space < 0.0 && shrink_weight > 0.0) {
        s = base + free_space * (nodes[c].shrink * base) / shrink_weight;
    }
    return clampf(s, nodes[c].size_min[a], nodes[c].size_max[a]);
}

const LANES: u32 = 64u;
const MAX_GROUPS: u32 = 65535u;

var<workgroup> lane_values: array<f32, 64>;
var<workgroup> lane_steps: array<f32, 64>;

fn reduce_sum(t: u32, v: f32) -> f32 {
    lane_values[t] = v;
    workgroupBarrier();
    for (var s = LANES / 2u; s > 0u; s = s >> 1u) {
        if (t < s) {
            lane_values[t] += lane_values[t + s];
        }
        workgroupBarrier();
    }
    let total = lane_values[0];
    workgroupBarrier();
    return total;
}

fn reduce_max(t: u32, v: f32) -> f32 {
    lane_values[t] = v;
    workgroupBarrier();
    for (var s = LANES / 2u; s > 0u; s = s >> 1u) {
        if (t < s) {
            lane_values[t] = max(lane_values[t], lane_values[t + s]);
        }
        workgroupBarrier();
    }
    let top = lane_values[0];
    workgroupBarrier();
    return top;
}

// Explicit size wins over the natural/view size, then clamp per axis.
fn measure_axis(i: u32, natural: f32, k: u32) -> f32 {
    var v = natural;
    if (nodes[i].size[k] != AUTO) {
        v = nodes[i].size[k];
    }
    return clampf(v, nodes[i].size_min[k], nodes[i].size_max[k]);
}

@compute @workgroup_size(64)
fn measure(@builtin(workgroup_id) wg: vec3<u32>, @builtin(local_invocation_index) t: u32) {
    let idx = wg.y * MAX_GROUPS + wg.x;
    if (idx >= frame.level_count) {
        return;
    }
    let i = order[frame.level_start + idx];
    let start = nodes[i].child_start;
    let count = nodes[i].child_count;
    let chunk = (count + LANES - 1u) / LANES;
    let lo = min(t * chunk, count);
    let hi = min(lo + chunk, count);
    var content = vec2<f32>(0.0, 0.0);
    if (count == 0u) {
            } else if (nodes[i].kind == KIND_STACK) {
        let a = nodes[i].axis;
        let b = 1u - a;
        var sum = 0.0;
        var cross = 0.0;
        for (var k = lo; k < hi; k++) {
            let c = children[start + k];
            sum += base_main(c, a) + nodes[c].margin[a] + nodes[c].margin[a + 2u];
            cross = max(cross, natural[c][b] + nodes[c].margin[b] + nodes[c].margin[b + 2u]);
        }
        let total = reduce_sum(t, sum);
        let cross_max = reduce_max(t, cross);
        // FXC cannot assign through a dynamic vector component; build whole.
        let main = select(0.0, total + nodes[i].gap * (f32(count) - 1.0), count > 0u);
        content = select(vec2<f32>(cross_max, main), vec2<f32>(main, cross_max), a == 0u);
    } else {
        var mx = vec2<f32>(0.0, 0.0);
        for (var k = lo; k < hi; k++) {
            let c = children[start + k];
            mx.x = max(mx.x, natural[c].x + nodes[c].margin[0] + nodes[c].margin[2]);
            mx.y = max(mx.y, natural[c].y + nodes[c].margin[1] + nodes[c].margin[3]);
        }
        content = vec2<f32>(reduce_max(t, mx.x), reduce_max(t, mx.y));
    }
    let pad = vec2<f32>(
        nodes[i].padding[0] + nodes[i].padding[2] + nodes[i].border[0] + nodes[i].border[2],
        nodes[i].padding[1] + nodes[i].padding[3] + nodes[i].border[1] + nodes[i].border[3],
    );
    let result = vec2<f32>(
        measure_axis(i, content.x + pad.x, 0u),
        measure_axis(i, content.y + pad.y, 1u),
    );
    if (t == 0u) {
        natural[i] = result;
    }
}

@compute @workgroup_size(64)
fn place(@builtin(workgroup_id) wg: vec3<u32>, @builtin(local_invocation_index) t: u32) {
    let idx = wg.y * MAX_GROUPS + wg.x;
    if (idx >= frame.level_count) {
        return;
    }
    let i = order[frame.level_start + idx];
    var r: Rect;
    if (nodes[i].parent == NONE) {
        let view = vec2<f32>(frame.view_w, frame.view_h);
        let size = vec2<f32>(
            measure_axis(i, view.x, 0u),
            measure_axis(i, view.y, 1u),
        );
        r = Rect(0.0, 0.0, size.x, size.y);
        if (t == 0u) {
            rects[i] = r;
        }
    } else {
        r = rects[i];
    }
    let ix = r.x + nodes[i].padding[0] + nodes[i].border[0];
    let iy = r.y + nodes[i].padding[1] + nodes[i].border[1];
    let iw = max(r.w - (nodes[i].padding[0] + nodes[i].padding[2] + nodes[i].border[0] + nodes[i].border[2]), 0.0);
    let ih = max(r.h - (nodes[i].padding[1] + nodes[i].padding[3] + nodes[i].border[1] + nodes[i].border[3]), 0.0);

    let start = nodes[i].child_start;
    let count = nodes[i].child_count;
    let chunk = (count + LANES - 1u) / LANES;
    let lo = min(t * chunk, count);
    let hi = min(lo + chunk, count);

    if (count == 0u) {
        return;
    }
    if (nodes[i].kind != KIND_STACK) {
        var sx = 0.0;
        var sy = 0.0;
        if (nodes[i].kind == KIND_CLIP) {
            sx = nodes[i].scroll[0];
            sy = nodes[i].scroll[1];
        }
        for (var k = lo; k < hi; k++) {
            let c = children[start + k];
            rects[c] = Rect((ix - sx) + nodes[c].margin[0], (iy - sy) + nodes[c].margin[1], natural[c].x, natural[c].y);
        }
        return;
    }

    let a = nodes[i].axis;
    let b = 1u - a;
    let origin = vec2<f32>(ix, iy);
    let inner = vec2<f32>(iw, ih);
    var sum_l = 0.0;
    var grow_l = 0.0;
    var weight_l = 0.0;
    for (var k = lo; k < hi; k++) {
        let c = children[start + k];
        let base = base_main(c, a);
        sum_l += base + nodes[c].margin[a] + nodes[c].margin[a + 2u];
        grow_l += nodes[c].grow;
        weight_l += nodes[c].shrink * base;
    }
    let sum = reduce_sum(t, sum_l);
    let grow = reduce_sum(t, grow_l);
    let shrink_weight = reduce_sum(t, weight_l);
    var gaps = 0.0;
    if (count > 0u) {
        gaps = nodes[i].gap * (f32(count) - 1.0);
    }
    let free_space = inner[a] - sum - gaps;

    var used_l = 0.0;
    for (var k = lo; k < hi; k++) {
        let c = children[start + k];
        used_l += main_size(c, a, free_space, grow, shrink_weight) + nodes[c].margin[a] + nodes[c].margin[a + 2u];
    }
    let used = reduce_sum(t, used_l);
    let leftover = max(inner[a] - used - gaps, 0.0);
    var first = 0.0;
    var extra = 0.0;
    let justify = nodes[i].justify_content;
    if (justify == JUSTIFY_CENTER) {
        first = leftover / 2.0;
    } else if (justify == JUSTIFY_END) {
        first = leftover;
    } else if (justify == JUSTIFY_BETWEEN && count > 1u) {
        extra = leftover / (f32(count) - 1.0);
    }

    var step_l = 0.0;
    for (var k = lo; k < hi; k++) {
        let c = children[start + k];
        step_l += nodes[c].margin[a] + main_size(c, a, free_space, grow, shrink_weight) + nodes[c].margin[a + 2u] + nodes[i].gap + extra;
    }
    lane_steps[t] = step_l;
    workgroupBarrier();
    var pos = first;
    for (var u = 0u; u < t; u++) {
        pos += lane_steps[u];
    }

    for (var k = lo; k < hi; k++) {
        let c = children[start + k];
        let s = main_size(c, a, free_space, grow, shrink_weight);
        let m0 = nodes[c].margin[a];
        let m1 = nodes[c].margin[a + 2u];
        let c0 = nodes[c].margin[b];
        let c1 = nodes[c].margin[b + 2u];
        let avail = max(inner[b] - c0 - c1, 0.0);
        var cross = natural[c][b];
        if (nodes[i].align_items == ALIGN_STRETCH && nodes[c].size[b] == AUTO) {
            cross = clampf(avail, nodes[c].size_min[b], nodes[c].size_max[b]);
        }
        let room = max(inner[b] - (cross + c0 + c1), 0.0);
        var offset = 0.0;
        if (nodes[i].align_items == ALIGN_CENTER) {
            offset = room / 2.0;
        } else if (nodes[i].align_items == ALIGN_END) {
            offset = room;
        }
        let main_pos = origin[a] + pos + m0;
        let cross_pos = origin[b] + offset + c0;
        if (a == 0u) {
            rects[c] = Rect(main_pos, cross_pos, s, cross);
        } else {
            rects[c] = Rect(cross_pos, main_pos, cross, s);
        }
        pos += m0 + s + m1 + nodes[i].gap + extra;
    }
}

fn paint_bounds(i: u32) -> vec4<f32> {
    let r = rects[i];
    var b = vec4<f32>(r.x, r.y, r.x + r.w, r.y + r.h);
    if (paints[i].shadow_color[3] > 0.0) {
        let e = paints[i].shadow_spread + paints[i].shadow_blur;
        let ox = paints[i].shadow_offset[0];
        let oy = paints[i].shadow_offset[1];
        b.x = min(b.x, r.x + ox - e);
        b.y = min(b.y, r.y + oy - e);
        b.z = max(b.z, r.x + r.w + ox + e);
        b.w = max(b.w, r.y + r.h + oy + e);
    }
    return b;
}

@compute @workgroup_size(64)
fn clip_pass(@builtin(global_invocation_id) gid: vec3<u32>) {
    let i = gid.x;
    if (i >= frame.node_count) {
        return;
    }
    var c = vec4<f32>(0.0, 0.0, frame.view_w, frame.view_h);
    var p = nodes[i].parent;
    while (p != NONE) {
        if (nodes[p].kind == KIND_CLIP) {
            let r = rects[p];
            c.x = max(c.x, r.x);
            c.y = max(c.y, r.y);
            c.z = min(c.z, r.x + r.w);
            c.w = min(c.w, r.y + r.h);
        }
        p = nodes[p].parent;
    }
    let b = paint_bounds(i);
    let visible = min(b.z, c.z) > max(b.x, c.x) && min(b.w, c.w) > max(b.y, c.y);
    clips[i] = Clip(c.x, c.y, c.z, c.w, select(0u, 1u, visible));
}

@compute @workgroup_size(64)
fn emit(@builtin(global_invocation_id) gid: vec3<u32>) {
    let i = gid.x;
    if (i >= frame.node_count) {
        return;
    }
    let r = rects[i];
    let cl = clips[i];
    let b = paint_bounds(i);
    var bounds = vec4<f32>(0.0, 0.0, 0.0, 0.0);
    if (cl.visible != 0u) {
        bounds = vec4<f32>(max(b.x, cl.x0), max(b.y, cl.y0), min(b.z, cl.x1), min(b.w, cl.y1));
    }
    let half_min = 0.5 * min(r.w, r.h);
    let rad = v4(paints[i].corner_radius);
    let rad_clamped = max(min(rad, vec4<f32>(half_min)), vec4<f32>(0.0));
    let bw = nodes[i].border;
    let sh = paints[i].shadow_offset;
    let dir = vec2<f32>(cos(paints[i].gradient_angle), sin(paints[i].gradient_angle));
    let span = abs(r.w * dir.x) + abs(r.h * dir.y);
    cmds[slots[i]] = Cmd(
        array<f32, 4>(bounds.x, bounds.y, bounds.z, bounds.w),
        array<f32, 4>(r.x, r.y, r.x + r.w, r.y + r.h),
        array<f32, 4>(cl.x0, cl.y0, cl.x1, cl.y1),
        array<f32, 4>(bw[0], bw[1], bw[2], bw[3]),
        array<f32, 4>(rad_clamped.x, rad_clamped.y, rad_clamped.z, rad_clamped.w),
        paints[i].fill,
        paints[i].fill_end,
        paints[i].border_color,
        paints[i].shadow_color,
        array<f32, 4>(sh[0], sh[1], paints[i].shadow_blur, paints[i].shadow_spread),
        array<f32, 4>(dir.x, dir.y, span, 0.0),
    );
}

@compute @workgroup_size(64)
fn emit_glyph(@builtin(global_invocation_id) gid: vec3<u32>) {
    let i = gid.y * (MAX_GROUPS * 64u) + gid.x;
    if (i >= frame.glyph_count) {
        return;
    }
    let g = glyphs[i];
    let quad = vec4<f32>(
        g.x,
        g.y,
        g.x + f32(g.size & 0xffffu),
        g.y + f32(g.size >> 16u),
    );
    let cl = glyph_clips[g.clip];
    let bounds = vec4<f32>(max(quad.x, cl.x), max(quad.y, cl.y), min(quad.z, cl.z), min(quad.w, cl.w));
    let color = unpack4x8unorm(g.color);
    let zero = array<f32, 4>(0.0, 0.0, 0.0, 0.0);
    cmds[g.dest] = Cmd(
        array<f32, 4>(bounds.x, bounds.y, bounds.z, bounds.w),
        array<f32, 4>(quad.x, quad.y, quad.z, quad.w),
        array<f32, 4>(cl.x, cl.y, cl.z, cl.w),
        array<f32, 4>(f32(g.atlas & 0xffffu), f32(g.atlas >> 16u), 0.0, 0.0),
        zero,
        array<f32, 4>(color.x, color.y, color.z, color.w),
        array<f32, 4>(color.x, color.y, color.z, color.w),
        zero,
        zero,
        zero,
        array<f32, 4>(0.0, 0.0, 0.0, f32(KIND_ATLAS)),
    );
}

fn tile_range(ci: u32) -> vec4<i32> {
    let b = cmds[ci].bounds;
    if (!(b[2] > b[0] && b[3] > b[1])) {
        return vec4<i32>(0, 0, 0, 0);
    }
    let t = f32(TILE);
    return vec4<i32>(
        max(i32(floor(b[0] / t)), 0),
        max(i32(floor(b[1] / t)), 0),
        min(i32(ceil(b[2] / t)), i32(frame.tiles_x)),
        min(i32(ceil(b[3] / t)), i32(frame.tiles_y)),
    );
}

@compute @workgroup_size(64)
fn bin_count(@builtin(workgroup_id) wg: vec3<u32>, @builtin(local_invocation_index) t: u32) {
    let i = wg.y * MAX_GROUPS + wg.x;
    if (i >= frame.cmd_count) {
        return;
    }
    let tr = tile_range(i);
    let w = tr.z - tr.x;
    let h = tr.w - tr.y;
    if (w <= 0 || h <= 0) {
        return;
    }
    let total = u32(w * h);
    for (var k = t; k < total; k += LANES) {
        let tx = tr.x + i32(k % u32(w));
        let ty = tr.y + i32(k / u32(w));
        atomicAdd(&tile_count[u32(ty) * frame.tiles_x + u32(tx)], 1u);
    }
}

var<workgroup> partial: array<u32, 256>;

@compute @workgroup_size(256)
fn scan(@builtin(local_invocation_index) t: u32) {
    let n = frame.tiles_x * frame.tiles_y;
    let chunk = (n + SCAN_THREADS - 1u) / SCAN_THREADS;
    let s = min(t * chunk, n);
    let e = min(s + chunk, n);
    var sum = 0u;
    for (var k = s; k < e; k++) {
        sum += atomicLoad(&tile_count[k]);
    }
    partial[t] = sum;
    workgroupBarrier();
    for (var off = 1u; off < SCAN_THREADS; off = off << 1u) {
        var v = partial[t];
        if (t >= off) {
            v += partial[t - off];
        }
        workgroupBarrier();
        partial[t] = v;
        workgroupBarrier();
    }
    var run = partial[t] - sum;
    for (var k = s; k < e; k++) {
        let c = atomicLoad(&tile_count[k]);
        tile_start[k] = run;
        run += c;
        atomicStore(&tile_count[k], 0u);
    }
}

@compute @workgroup_size(64)
fn bin_fill(@builtin(workgroup_id) wg: vec3<u32>, @builtin(local_invocation_index) t: u32) {
    let i = wg.y * MAX_GROUPS + wg.x;
    if (i >= frame.cmd_count) {
        return;
    }
    let tr = tile_range(i);
    let w = tr.z - tr.x;
    let h = tr.w - tr.y;
    if (w <= 0 || h <= 0) {
        return;
    }
    let total = u32(w * h);
    for (var k = t; k < total; k += LANES) {
        let tx = tr.x + i32(k % u32(w));
        let ty = tr.y + i32(k / u32(w));
        let tile = u32(ty) * frame.tiles_x + u32(tx);
        let slot = tile_start[tile] + atomicAdd(&tile_count[tile], 1u);
        if (slot < frame.list_capacity) {
            tile_list[slot] = i;
        } else {
            atomicAdd(&stats[0], 1u);
        }
    }
}

fn tile_len(t: u32) -> u32 {
    let start = tile_start[t];
    let room = select(0u, frame.list_capacity - start, start < frame.list_capacity);
    return min(atomicLoad(&tile_count[t]), room);
}

@compute @workgroup_size(64)
fn bin_sort(@builtin(global_invocation_id) gid: vec3<u32>) {
    let t = gid.x;
    if (t >= frame.tiles_x * frame.tiles_y) {
        return;
    }
    let start = tile_start[t];
    let len = tile_len(t);
    for (var k = 1u; k < len; k++) {
        let v = tile_list[start + k];
        var j = k;
        while (j > 0u && tile_list[start + j - 1u] > v) {
            tile_list[start + j] = tile_list[start + j - 1u];
            j--;
        }
        tile_list[start + j] = v;
    }
}

fn coverage(d: f32) -> f32 {
    return clamp(0.5 - d, 0.0, 1.0);
}

fn box_coverage(p: vec2<f32>, clip: vec4<f32>) -> f32 {
    let x = clamp(min(p.x + 0.5, clip.z) - max(p.x - 0.5, clip.x), 0.0, 1.0);
    let y = clamp(min(p.y + 0.5, clip.w) - max(p.y - 0.5, clip.y), 0.0, 1.0);
    return x * y;
}

fn round_rect_distance(p: vec2<f32>, lo: vec2<f32>, hi: vec2<f32>, r: vec4<f32>) -> f32 {
    let center = (lo + hi) * 0.5;
    let half = (hi - lo) * 0.5;
    let right = p.x >= center.x;
    let bottom = p.y >= center.y;
    let top_r = select(r.x, r.y, right);
    let bottom_r = select(r.w, r.z, right);
    let rad = select(top_r, bottom_r, bottom);
    let q = abs(p - center) - half + vec2<f32>(rad);
    return length(max(q, vec2<f32>(0.0))) + min(max(q.x, q.y), 0.0) - rad;
}

fn under(acc: vec4<f32>, rgb: vec3<f32>, a: f32) -> vec4<f32> {
    return acc + vec4<f32>(rgb * a, a) * (1.0 - acc.w);
}

fn shade_glyph(c: Cmd, p: vec2<f32>, acc: vec4<f32>) -> vec4<f32> {
    let b = c.bounds;
    if (p.x + 0.5 <= b[0] || p.x - 0.5 >= b[2] || p.y + 0.5 <= b[1] || p.y - 0.5 >= b[3]) {
        return acc;
    }
    let pixel = floor(p);
    var cov = 0.0;
    let q = vec2<i32>(pixel) - vec2<i32>(i32(c.rect[0]), i32(c.rect[1]));
    if (q.x >= 0 && q.y >= 0 && f32(q.x) < c.rect[2] - c.rect[0] && f32(q.y) < c.rect[3] - c.rect[1]) {
        cov = textureLoad(atlas, vec2<i32>(i32(c.border[0]), i32(c.border[1])) + q, 0).r;
    }
    let color = v4(c.fill);
    return under(acc, color.rgb, color.a * cov * box_coverage(p, v4(c.clip)));
}

fn shade(ci: u32, p: vec2<f32>, acc_in: vec4<f32>) -> vec4<f32> {
    let c = cmds[ci];
    if (u32(c.gradient[3]) == KIND_ATLAS) {
        return shade_glyph(c, p, acc_in);
    }
    let b = c.bounds;
    if (p.x + 0.5 <= b[0] || p.x - 0.5 >= b[2] || p.y + 0.5 <= b[1] || p.y - 0.5 >= b[3]) {
        return acc_in;
    }
    var acc = acc_in;
    let clip_cov = box_coverage(p, v4(c.clip));
    let lo = vec2<f32>(c.rect[0], c.rect[1]);
    let hi = vec2<f32>(c.rect[2], c.rect[3]);
    let rad = v4(c.radius);

        if (p.x > lo.x - 0.5 && p.x < hi.x + 0.5 && p.y > lo.y - 0.5 && p.y < hi.y + 0.5) {
        let outer = coverage(round_rect_distance(p, lo, hi, rad)) * clip_cov;

        let bw = c.border;
        let border_color = v4(c.border_color);
        if (bw[0] + bw[1] + bw[2] + bw[3] > 0.0 && border_color.w > 0.0) {
            let ilo = lo + vec2<f32>(bw[0], bw[1]);
            let ihi = hi - vec2<f32>(bw[2], bw[3]);
            let irad = max(
                rad - vec4<f32>(max(bw[0], bw[1]), max(bw[1], bw[2]), max(bw[2], bw[3]), max(bw[3], bw[0])),
                vec4<f32>(0.0),
            );
            var inner = 0.0;
            if (ihi.x > ilo.x && ihi.y > ilo.y) {
                inner = coverage(round_rect_distance(p, ilo, ihi, irad));
            }
            acc = under(acc, border_color.rgb, border_color.w * outer * (1.0 - inner));
        }

        let center = (lo + hi) * 0.5;
        let dir = vec2<f32>(c.gradient[0], c.gradient[1]);
        let span = c.gradient[2];
        var t = 0.5;
        if (span > 0.0) {
            t = clamp(dot(p - center, dir) / span + 0.5, 0.0, 1.0);
        }
        let fill = mix(v4(c.fill), v4(c.fill_end), t);
        acc = under(acc, fill.rgb, fill.a * outer);
    }

    let shadow_color = v4(c.shadow_color);
    if (shadow_color.w > 0.0 && acc.w < OPAQUE) {
        let spread = c.shadow[3];
        let blur = c.shadow[2];
        let offset = vec2<f32>(c.shadow[0], c.shadow[1]);
        let d = round_rect_distance(
            p,
            lo + offset - vec2<f32>(spread),
            hi + offset + vec2<f32>(spread),
            max(rad + vec4<f32>(spread), vec4<f32>(0.0)),
        );
        var a = coverage(d);
        if (blur > 0.0) {
            a = 1.0 - smoothstep(-blur, blur, d);
        }
        acc = under(acc, shadow_color.rgb, shadow_color.w * a * clip_cov);
    }
    return acc;
}

@compute @workgroup_size(16, 16)
fn raster(@builtin(workgroup_id) wg: vec3<u32>, @builtin(local_invocation_id) lid: vec3<u32>) {
    let t = wg.y * frame.tiles_x + wg.x;
    let px = wg.x * TILE + lid.x;
    let py = wg.y * TILE + lid.y;
    let p = vec2<f32>(f32(px) + 0.5, f32(py) + 0.5);
    let start = tile_start[t];
    let len = tile_len(t);
    var acc = vec4<f32>(0.0);
    for (var k = len; k > 0u; k--) {
        acc = shade(tile_list[start + k - 1u], p, acc);
        if (acc.w >= OPAQUE) {
            break;
        }
    }
    if (f32(px) < frame.view_w && f32(py) < frame.view_h) {
        textureStore(output_image, vec2<i32>(i32(px), i32(py)), acc);
    }
}

// --- Windows WARP AV 診断: measure 本体の二分探索 ---
// `CONTIXION_GPU_MEASURE_VARIANT` で measure の代わりに 1 本だけ発行する。
// 全 variant が measure の 5 束縛を参照し続ける (sink) ので bind group
// layout の形状は measure と同一。実際に実行されるアクセスだけが違う。
// sink の条件は実行時には成立しない (level_count が NONE になることはない)。
fn measure_diag_sink(t: u32) {
    // t == 0 ガード必須: 無いと全 thread が natural[0] へ書く形になり
    // FXC が X3694 (race condition writing to shared resource) で
    // pipeline 生成を拒否する (variant が一切実行されなかった真因)。
    if (t == 0u && frame.level_count == NONE) {
        natural[0] = vec2<f32>(f32(nodes[0].kind + order[0] + children[0]), frame.view_w);
    }
}

@compute @workgroup_size(64)
fn measure_diag_empty(@builtin(workgroup_id) wg: vec3<u32>, @builtin(local_invocation_index) t: u32) {
    measure_diag_sink(t);
}

@compute @workgroup_size(64)
fn measure_diag_frame(@builtin(workgroup_id) wg: vec3<u32>, @builtin(local_invocation_index) t: u32) {
    if (t == 0u) {
        natural[0] = vec2<f32>(frame.view_w, f32(frame.level_count));
    }
    measure_diag_sink(t);
}

@compute @workgroup_size(64)
fn measure_diag_order(@builtin(workgroup_id) wg: vec3<u32>, @builtin(local_invocation_index) t: u32) {
    let idx = wg.y * MAX_GROUPS + wg.x;
    if (idx >= frame.level_count) {
        return;
    }
    let i = order[frame.level_start + idx];
    if (t == 0u) {
        natural[0] = vec2<f32>(f32(i), 0.0);
    }
    measure_diag_sink(t);
}

@compute @workgroup_size(64)
fn measure_diag_node(@builtin(workgroup_id) wg: vec3<u32>, @builtin(local_invocation_index) t: u32) {
    let idx = wg.y * MAX_GROUPS + wg.x;
    if (idx >= frame.level_count) {
        return;
    }
    let i = order[frame.level_start + idx];
    let start = nodes[i].child_start;
    let count = nodes[i].child_count;
    let kind = nodes[i].kind;
    if (t == 0u) {
        natural[0] = vec2<f32>(f32(start + count), f32(kind));
    }
    measure_diag_sink(t);
}

@compute @workgroup_size(64)
fn measure_diag_writeonly(@builtin(workgroup_id) wg: vec3<u32>, @builtin(local_invocation_index) t: u32) {
    let idx = wg.y * MAX_GROUPS + wg.x;
    if (idx >= frame.level_count) {
        return;
    }
    let i = order[frame.level_start + idx];
    if (t == 0u) {
        natural[i] = vec2<f32>(1.0, 2.0);
    }
    measure_diag_sink(t);
}

// 子なしノードの経路だけ: pad + measure_axis、loop も barrier もなし。
@compute @workgroup_size(64)
fn measure_diag_leaf(@builtin(workgroup_id) wg: vec3<u32>, @builtin(local_invocation_index) t: u32) {
    let idx = wg.y * MAX_GROUPS + wg.x;
    if (idx >= frame.level_count) {
        return;
    }
    let i = order[frame.level_start + idx];
    let pad = vec2<f32>(
        nodes[i].padding[0] + nodes[i].padding[2] + nodes[i].border[0] + nodes[i].border[2],
        nodes[i].padding[1] + nodes[i].padding[3] + nodes[i].border[1] + nodes[i].border[3],
    );
    let result = vec2<f32>(
        measure_axis(i, pad.x, 0u),
        measure_axis(i, pad.y, 1u),
    );
    if (t == 0u) {
        natural[i] = result;
    }
    measure_diag_sink(t);
}

// Box 経路の子 loop だけ: children / natural[c] / margin 読み、barrier なし。
@compute @workgroup_size(64)
fn measure_diag_loop(@builtin(workgroup_id) wg: vec3<u32>, @builtin(local_invocation_index) t: u32) {
    let idx = wg.y * MAX_GROUPS + wg.x;
    if (idx >= frame.level_count) {
        return;
    }
    let i = order[frame.level_start + idx];
    let start = nodes[i].child_start;
    let count = nodes[i].child_count;
    let chunk = (count + LANES - 1u) / LANES;
    let lo = min(t * chunk, count);
    let hi = min(lo + chunk, count);
    var mx = vec2<f32>(0.0, 0.0);
    for (var k = lo; k < hi; k++) {
        let c = children[start + k];
        mx.x = max(mx.x, natural[c].x + nodes[c].margin[0] + nodes[c].margin[2]);
        mx.y = max(mx.y, natural[c].y + nodes[c].margin[1] + nodes[c].margin[3]);
    }
    if (t == 0u) {
        natural[i] = mx;
    }
    measure_diag_sink(t);
}

// 子 loop + reduce_max (barrier あり)。pad / measure_axis なし。
@compute @workgroup_size(64)
fn measure_diag_reduce(@builtin(workgroup_id) wg: vec3<u32>, @builtin(local_invocation_index) t: u32) {
    let idx = wg.y * MAX_GROUPS + wg.x;
    if (idx >= frame.level_count) {
        return;
    }
    let i = order[frame.level_start + idx];
    let start = nodes[i].child_start;
    let count = nodes[i].child_count;
    let chunk = (count + LANES - 1u) / LANES;
    let lo = min(t * chunk, count);
    let hi = min(lo + chunk, count);
    var mx = vec2<f32>(0.0, 0.0);
    for (var k = lo; k < hi; k++) {
        let c = children[start + k];
        mx.x = max(mx.x, natural[c].x + nodes[c].margin[0] + nodes[c].margin[2]);
        mx.y = max(mx.y, natural[c].y + nodes[c].margin[1] + nodes[c].margin[3]);
    }
    let content = vec2<f32>(reduce_max(t, mx.x), reduce_max(t, mx.y));
    if (t == 0u) {
        natural[i] = content;
    }
    measure_diag_sink(t);
}

// measure 本体そのまま。最後の natural[i] 書き込みだけ実行されない。
@compute @workgroup_size(64)
fn measure_diag_nowrite(@builtin(workgroup_id) wg: vec3<u32>, @builtin(local_invocation_index) t: u32) {
    let idx = wg.y * MAX_GROUPS + wg.x;
    if (idx >= frame.level_count) {
        return;
    }
    let i = order[frame.level_start + idx];
    let start = nodes[i].child_start;
    let count = nodes[i].child_count;
    let chunk = (count + LANES - 1u) / LANES;
    let lo = min(t * chunk, count);
    let hi = min(lo + chunk, count);
    var content = vec2<f32>(0.0, 0.0);
    if (count == 0u) {
    } else if (nodes[i].kind == KIND_STACK) {
        let a = nodes[i].axis;
        let b = 1u - a;
        var sum = 0.0;
        var cross = 0.0;
        for (var k = lo; k < hi; k++) {
            let c = children[start + k];
            sum += base_main(c, a) + nodes[c].margin[a] + nodes[c].margin[a + 2u];
            cross = max(cross, natural[c][b] + nodes[c].margin[b] + nodes[c].margin[b + 2u]);
        }
        let total = reduce_sum(t, sum);
        let cross_max = reduce_max(t, cross);
        let main = select(0.0, total + nodes[i].gap * (f32(count) - 1.0), count > 0u);
        content = select(vec2<f32>(cross_max, main), vec2<f32>(main, cross_max), a == 0u);
    } else {
        var mx = vec2<f32>(0.0, 0.0);
        for (var k = lo; k < hi; k++) {
            let c = children[start + k];
            mx.x = max(mx.x, natural[c].x + nodes[c].margin[0] + nodes[c].margin[2]);
            mx.y = max(mx.y, natural[c].y + nodes[c].margin[1] + nodes[c].margin[3]);
        }
        content = vec2<f32>(reduce_max(t, mx.x), reduce_max(t, mx.y));
    }
    let pad = vec2<f32>(
        nodes[i].padding[0] + nodes[i].padding[2] + nodes[i].border[0] + nodes[i].border[2],
        nodes[i].padding[1] + nodes[i].padding[3] + nodes[i].border[1] + nodes[i].border[3],
    );
    let result = vec2<f32>(
        measure_axis(i, content.x + pad.x, 0u),
        measure_axis(i, content.y + pad.y, 1u),
    );
    if (t == 0u && frame.level_count == NONE) {
        natural[i] = result;
    }
    measure_diag_sink(t);
}

// --- 第2段: variant 全通過・実 measure のみ AV の切り分け ---
// 実本体にだけ残る要素: kind 分岐の両経路同居、Stack 経路の動的添字
// (margin[a] / natural[c][b] / base_main)、reduce_sum→reduce_max 連鎖、
// barrier の有無が dispatch ごとに変わること。

// 本体から Stack 分岐だけ除去。
@compute @workgroup_size(64)
fn measure_diag_boxfull(@builtin(workgroup_id) wg: vec3<u32>, @builtin(local_invocation_index) t: u32) {
    let idx = wg.y * MAX_GROUPS + wg.x;
    if (idx >= frame.level_count) {
        return;
    }
    let i = order[frame.level_start + idx];
    let start = nodes[i].child_start;
    let count = nodes[i].child_count;
    let chunk = (count + LANES - 1u) / LANES;
    let lo = min(t * chunk, count);
    let hi = min(lo + chunk, count);
    var content = vec2<f32>(0.0, 0.0);
    if (count == 0u) {
    } else {
        var mx = vec2<f32>(0.0, 0.0);
        for (var k = lo; k < hi; k++) {
            let c = children[start + k];
            mx.x = max(mx.x, natural[c].x + nodes[c].margin[0] + nodes[c].margin[2]);
            mx.y = max(mx.y, natural[c].y + nodes[c].margin[1] + nodes[c].margin[3]);
        }
        content = vec2<f32>(reduce_max(t, mx.x), reduce_max(t, mx.y));
    }
    let pad = vec2<f32>(
        nodes[i].padding[0] + nodes[i].padding[2] + nodes[i].border[0] + nodes[i].border[2],
        nodes[i].padding[1] + nodes[i].padding[3] + nodes[i].border[1] + nodes[i].border[3],
    );
    let result = vec2<f32>(
        measure_axis(i, content.x + pad.x, 0u),
        measure_axis(i, content.y + pad.y, 1u),
    );
    if (t == 0u) {
        natural[i] = result;
    }
    measure_diag_sink(t);
}

// kind 分岐なし、Stack 経路を無条件実行 (count==0 でも reduce する)。
@compute @workgroup_size(64)
fn measure_diag_stackfull(@builtin(workgroup_id) wg: vec3<u32>, @builtin(local_invocation_index) t: u32) {
    let idx = wg.y * MAX_GROUPS + wg.x;
    if (idx >= frame.level_count) {
        return;
    }
    let i = order[frame.level_start + idx];
    let start = nodes[i].child_start;
    let count = nodes[i].child_count;
    let chunk = (count + LANES - 1u) / LANES;
    let lo = min(t * chunk, count);
    let hi = min(lo + chunk, count);
    let a = nodes[i].axis;
    let b = 1u - a;
    var sum = 0.0;
    var cross = 0.0;
    for (var k = lo; k < hi; k++) {
        let c = children[start + k];
        sum += base_main(c, a) + nodes[c].margin[a] + nodes[c].margin[a + 2u];
        cross = max(cross, natural[c][b] + nodes[c].margin[b] + nodes[c].margin[b + 2u]);
    }
    let total = reduce_sum(t, sum);
    let cross_max = reduce_max(t, cross);
    let main = select(0.0, total + nodes[i].gap * (f32(count) - 1.0), count > 0u);
    let content = select(vec2<f32>(cross_max, main), vec2<f32>(main, cross_max), a == 0u);
    let pad = vec2<f32>(
        nodes[i].padding[0] + nodes[i].padding[2] + nodes[i].border[0] + nodes[i].border[2],
        nodes[i].padding[1] + nodes[i].padding[3] + nodes[i].border[1] + nodes[i].border[3],
    );
    let result = vec2<f32>(
        measure_axis(i, content.x + pad.x, 0u),
        measure_axis(i, content.y + pad.y, 1u),
    );
    if (t == 0u) {
        natural[i] = result;
    }
    measure_diag_sink(t);
}

// kind 分岐の両経路のみ。pad / measure_axis なし、content を直接書く。
@compute @workgroup_size(64)
fn measure_diag_kindboth(@builtin(workgroup_id) wg: vec3<u32>, @builtin(local_invocation_index) t: u32) {
    let idx = wg.y * MAX_GROUPS + wg.x;
    if (idx >= frame.level_count) {
        return;
    }
    let i = order[frame.level_start + idx];
    let start = nodes[i].child_start;
    let count = nodes[i].child_count;
    let chunk = (count + LANES - 1u) / LANES;
    let lo = min(t * chunk, count);
    let hi = min(lo + chunk, count);
    var content = vec2<f32>(0.0, 0.0);
    if (count == 0u) {
    } else if (nodes[i].kind == KIND_STACK) {
        let a = nodes[i].axis;
        let b = 1u - a;
        var sum = 0.0;
        var cross = 0.0;
        for (var k = lo; k < hi; k++) {
            let c = children[start + k];
            sum += base_main(c, a) + nodes[c].margin[a] + nodes[c].margin[a + 2u];
            cross = max(cross, natural[c][b] + nodes[c].margin[b] + nodes[c].margin[b + 2u]);
        }
        let total = reduce_sum(t, sum);
        let cross_max = reduce_max(t, cross);
        let main = select(0.0, total + nodes[i].gap * (f32(count) - 1.0), count > 0u);
        content = select(vec2<f32>(cross_max, main), vec2<f32>(main, cross_max), a == 0u);
    } else {
        var mx = vec2<f32>(0.0, 0.0);
        for (var k = lo; k < hi; k++) {
            let c = children[start + k];
            mx.x = max(mx.x, natural[c].x + nodes[c].margin[0] + nodes[c].margin[2]);
            mx.y = max(mx.y, natural[c].y + nodes[c].margin[1] + nodes[c].margin[3]);
        }
        content = vec2<f32>(reduce_max(t, mx.x), reduce_max(t, mx.y));
    }
    if (t == 0u) {
        natural[i] = content;
    }
    measure_diag_sink(t);
}

// Stack loop 本体のみ (動的添字 + base_main)。barrier なし。
@compute @workgroup_size(64)
fn measure_diag_dynloop(@builtin(workgroup_id) wg: vec3<u32>, @builtin(local_invocation_index) t: u32) {
    let idx = wg.y * MAX_GROUPS + wg.x;
    if (idx >= frame.level_count) {
        return;
    }
    let i = order[frame.level_start + idx];
    let start = nodes[i].child_start;
    let count = nodes[i].child_count;
    let chunk = (count + LANES - 1u) / LANES;
    let lo = min(t * chunk, count);
    let hi = min(lo + chunk, count);
    let a = nodes[i].axis;
    let b = 1u - a;
    var sum = 0.0;
    var cross = 0.0;
    for (var k = lo; k < hi; k++) {
        let c = children[start + k];
        sum += base_main(c, a) + nodes[c].margin[a] + nodes[c].margin[a + 2u];
        cross = max(cross, natural[c][b] + nodes[c].margin[b] + nodes[c].margin[b + 2u]);
    }
    if (t == 0u) {
        natural[i] = vec2<f32>(sum, cross);
    }
    measure_diag_sink(t);
}

// 子 loop + reduce_sum→reduce_max 連鎖のみ (静的添字)。
@compute @workgroup_size(64)
fn measure_diag_sumreduce(@builtin(workgroup_id) wg: vec3<u32>, @builtin(local_invocation_index) t: u32) {
    let idx = wg.y * MAX_GROUPS + wg.x;
    if (idx >= frame.level_count) {
        return;
    }
    let i = order[frame.level_start + idx];
    let start = nodes[i].child_start;
    let count = nodes[i].child_count;
    let chunk = (count + LANES - 1u) / LANES;
    let lo = min(t * chunk, count);
    let hi = min(lo + chunk, count);
    var sum = 0.0;
    var cross = 0.0;
    for (var k = lo; k < hi; k++) {
        let c = children[start + k];
        sum += natural[c].x + nodes[c].margin[0] + nodes[c].margin[2];
        cross = max(cross, natural[c].y + nodes[c].margin[1] + nodes[c].margin[3]);
    }
    let total = reduce_sum(t, sum);
    let cross_max = reduce_max(t, cross);
    if (t == 0u) {
        natural[i] = vec2<f32>(total, cross_max);
    }
    measure_diag_sink(t);
}

// measure 本体の完全コピー (sink 付き)。対照: これが通れば entry 名 /
// pipeline 文脈側、落ちれば本体の要素が引き金。
@compute @workgroup_size(64)
fn measure_diag_realclone(@builtin(workgroup_id) wg: vec3<u32>, @builtin(local_invocation_index) t: u32) {
    let idx = wg.y * MAX_GROUPS + wg.x;
    if (idx >= frame.level_count) {
        return;
    }
    let i = order[frame.level_start + idx];
    let start = nodes[i].child_start;
    let count = nodes[i].child_count;
    let chunk = (count + LANES - 1u) / LANES;
    let lo = min(t * chunk, count);
    let hi = min(lo + chunk, count);
    var content = vec2<f32>(0.0, 0.0);
    if (count == 0u) {
    } else if (nodes[i].kind == KIND_STACK) {
        let a = nodes[i].axis;
        let b = 1u - a;
        var sum = 0.0;
        var cross = 0.0;
        for (var k = lo; k < hi; k++) {
            let c = children[start + k];
            sum += base_main(c, a) + nodes[c].margin[a] + nodes[c].margin[a + 2u];
            cross = max(cross, natural[c][b] + nodes[c].margin[b] + nodes[c].margin[b + 2u]);
        }
        let total = reduce_sum(t, sum);
        let cross_max = reduce_max(t, cross);
        let main = select(0.0, total + nodes[i].gap * (f32(count) - 1.0), count > 0u);
        content = select(vec2<f32>(cross_max, main), vec2<f32>(main, cross_max), a == 0u);
    } else {
        var mx = vec2<f32>(0.0, 0.0);
        for (var k = lo; k < hi; k++) {
            let c = children[start + k];
            mx.x = max(mx.x, natural[c].x + nodes[c].margin[0] + nodes[c].margin[2]);
            mx.y = max(mx.y, natural[c].y + nodes[c].margin[1] + nodes[c].margin[3]);
        }
        content = vec2<f32>(reduce_max(t, mx.x), reduce_max(t, mx.y));
    }
    let pad = vec2<f32>(
        nodes[i].padding[0] + nodes[i].padding[2] + nodes[i].border[0] + nodes[i].border[2],
        nodes[i].padding[1] + nodes[i].padding[3] + nodes[i].border[1] + nodes[i].border[3],
    );
    let result = vec2<f32>(
        measure_axis(i, content.x + pad.x, 0u),
        measure_axis(i, content.y + pad.y, 1u),
    );
    if (t == 0u) {
        natural[i] = result;
    }
    measure_diag_sink(t);
}

// measure 本体の完全コピー (sink なし)。realclone との差は sink のみ。
@compute @workgroup_size(64)
fn measure_diag_nosink(@builtin(workgroup_id) wg: vec3<u32>, @builtin(local_invocation_index) t: u32) {
    let idx = wg.y * MAX_GROUPS + wg.x;
    if (idx >= frame.level_count) {
        return;
    }
    let i = order[frame.level_start + idx];
    let start = nodes[i].child_start;
    let count = nodes[i].child_count;
    let chunk = (count + LANES - 1u) / LANES;
    let lo = min(t * chunk, count);
    let hi = min(lo + chunk, count);
    var content = vec2<f32>(0.0, 0.0);
    if (count == 0u) {
    } else if (nodes[i].kind == KIND_STACK) {
        let a = nodes[i].axis;
        let b = 1u - a;
        var sum = 0.0;
        var cross = 0.0;
        for (var k = lo; k < hi; k++) {
            let c = children[start + k];
            sum += base_main(c, a) + nodes[c].margin[a] + nodes[c].margin[a + 2u];
            cross = max(cross, natural[c][b] + nodes[c].margin[b] + nodes[c].margin[b + 2u]);
        }
        let total = reduce_sum(t, sum);
        let cross_max = reduce_max(t, cross);
        let main = select(0.0, total + nodes[i].gap * (f32(count) - 1.0), count > 0u);
        content = select(vec2<f32>(cross_max, main), vec2<f32>(main, cross_max), a == 0u);
    } else {
        var mx = vec2<f32>(0.0, 0.0);
        for (var k = lo; k < hi; k++) {
            let c = children[start + k];
            mx.x = max(mx.x, natural[c].x + nodes[c].margin[0] + nodes[c].margin[2]);
            mx.y = max(mx.y, natural[c].y + nodes[c].margin[1] + nodes[c].margin[3]);
        }
        content = vec2<f32>(reduce_max(t, mx.x), reduce_max(t, mx.y));
    }
    let pad = vec2<f32>(
        nodes[i].padding[0] + nodes[i].padding[2] + nodes[i].border[0] + nodes[i].border[2],
        nodes[i].padding[1] + nodes[i].padding[3] + nodes[i].border[1] + nodes[i].border[3],
    );
    let result = vec2<f32>(
        measure_axis(i, content.x + pad.x, 0u),
        measure_axis(i, content.y + pad.y, 1u),
    );
    if (t == 0u) {
        natural[i] = result;
    }
}
