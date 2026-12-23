
// bin_fill: one workgroup per cmd; tile_count acts as the per-tile cursor.
[ngpu_compute]
[numthreads(64, 1, 1)]
void cs_main(Scattered<Cmd> cmds, Scattered<Interlocked<uint>> tile_count,
             Scattered<uint> tile_start, Scattered<uint> tile_list,
             Scattered<Interlocked<uint>> stats,
             Frame frame, GroupId wg, GroupThreadId gt) {
    uint i = wg.y * MAX_GROUPS + wg.x;
    if (i >= frame.cmd_count) {
        return;
    }
    int4 tr = tile_range(cmds, frame, i);
    int w = tr.z - tr.x;
    int h = tr.w - tr.y;
    if (w <= 0 || h <= 0) {
        return;
    }
    uint total = uint(w * h);
    for (uint k = gt.x; k < total; k += LANES) {
        int tx = tr.x + int(k % uint(w));
        int ty = tr.y + int(k / uint(w));
        uint tile = uint(ty) * frame.tiles_x + uint(tx);
        uint slot = tile_start[tile] + InterlockedAdd(tile_count[tile], 1u);
        if (slot < frame.list_capacity) {
            tile_list[slot] = i;
        } else {
            InterlockedAdd(stats[0], 1u);
        }
    }
}
