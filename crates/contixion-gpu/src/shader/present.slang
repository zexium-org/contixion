
import ngpu_std;

// Present copy: renderer target (Rgba8Unorm) to the surface frame image,
// 1:1 texel copy with no scaling or color conversion. Out-of-bounds source
// texels read as zero, matching the former fullscreen-triangle textureLoad.
// Width/height are scalar push words (a plain struct parameter would be
// a Broadcast/CBV binding instead, not push constants).
[ngpu_compute]
[numthreads(16, 16, 1)]
void cs_main(Interpolated<float4> source, DirectSpatial<float4> output,
             uint width, uint height, ThreadId id) {
    if (id.x >= width || id.y >= height) {
        return;
    }
    output[id.xy] = source.Load(int3(int(id.x), int(id.y), 0));
}
