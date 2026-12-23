
groupshared uint partial[256];

// scan: single workgroup exclusive prefix sum over tiles; zeroes tile_count
// so bin_fill can reuse it as the per-tile cursor.
[ngpu_compute]
[numthreads(256, 1, 1)]
void cs_main(Scattered<Interlocked<uint>> tile_count, Scattered<uint> tile_start,
             Frame frame, GroupThreadId gt) {
    uint t = gt.x;
    uint n = frame.tiles_x * frame.tiles_y;
    uint chunk = (n + SCAN_THREADS - 1u) / SCAN_THREADS;
    uint s = min(t * chunk, n);
    uint e = min(s + chunk, n);
    uint sum = 0u;
    for (uint k = s; k < e; k++) {
        sum += InterlockedLoad(tile_count[k]);
    }
    partial[t] = sum;
    GroupMemoryBarrierWithGroupSync();
    for (uint off = 1u; off < SCAN_THREADS; off = off << 1u) {
        uint v = partial[t];
        if (t >= off) {
            v += partial[t - off];
        }
        GroupMemoryBarrierWithGroupSync();
        partial[t] = v;
        GroupMemoryBarrierWithGroupSync();
    }
    uint run = partial[t] - sum;
    for (uint k = s; k < e; k++) {
        uint c = InterlockedLoad(tile_count[k]);
        tile_start[k] = run;
        run += c;
        InterlockedStore(tile_count[k], 0u);
    }
}
