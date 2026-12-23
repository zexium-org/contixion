
import ngpu_std;

// Test readback: target texture to a tightly packed RGBA8 buffer
// (R in the low byte), one uint per pixel. Width/height are scalar
// push words (a plain struct parameter would be a Broadcast/CBV
// binding instead, not push constants).
[ngpu_compute]
[numthreads(16, 16, 1)]
void cs_main(Interpolated<float4> source, Scattered<uint> output,
             uint width, uint height, ThreadId id) {
    if (id.x >= width || id.y >= height) {
        return;
    }
    float4 c = source.Load(int3(int(id.x), int(id.y), 0));
    uint4 bytes = uint4(round(saturate(c) * 255.0));
    output[id.y * width + id.x] =
        bytes.x | (bytes.y << 8u) | (bytes.z << 16u) | (bytes.w << 24u);
}
