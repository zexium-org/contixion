
// bin_sort: one thread per tile, insertion sort ascending (painter order).
[ngpu_compute]
[numthreads(64, 1, 1)]
void cs_main(Scattered<Interlocked<uint>> tile_count, Scattered<uint> tile_start,
             Scattered<uint> tile_list, Frame frame, ThreadId gid) {
    uint t = gid.x;
    if (t >= frame.tiles_x * frame.tiles_y) {
        return;
    }
    uint start = tile_start[t];
    uint len = tile_len(tile_start, tile_count, frame, t);
    for (uint k = 1u; k < len; k++) {
        uint v = tile_list[start + k];
        uint j = k;
        while (j > 0u && tile_list[start + j - 1u] > v) {
            tile_list[start + j] = tile_list[start + j - 1u];
            j--;
        }
        tile_list[start + j] = v;
    }
}
