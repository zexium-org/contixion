
// bin_count: one workgroup per cmd, lanes stride over the cmd's tiles.
[ngpu_compute]
[numthreads(64, 1, 1)]
void cs_main(Scattered<Cmd> cmds, Scattered<Interlocked<uint>> tile_count,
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
        InterlockedAdd(tile_count[uint(ty) * frame.tiles_x + uint(tx)], 1u);
    }
}
