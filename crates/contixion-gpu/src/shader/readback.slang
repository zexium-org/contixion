
import ngpu_std;

// Test readback: target texture to a tightly packed RGBA8 buffer
// (R in the low byte), one uint per pixel.
struct ReadbackParams {
    width: uint,
    height: uint,
};

[ngpu_compute]
[numthreads(16, 16, 1)]
void cs_main(Interpolated<float4> source, Scattered<uint> output,
             ReadbackParams params, ThreadId id) {
    if (id.x >= params.width || id.y >= params.height) {
        return;
    }
    float4 c = source.Load(int3(int(id.x), int(id.y), 0));
    uint4 bytes = uint4(round(saturate(c) * 255.0));
    output[id.y * params.width + id.x] =
        bytes.x | (bytes.y << 8u) | (bytes.z << 16u) | (bytes.w << 24u);
}
