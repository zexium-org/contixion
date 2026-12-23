
import ngpu_std;

// Present copy: renderer target (Rgba8Unorm) to the surface frame image,
// 1:1 texel copy with no scaling or color conversion. Out-of-bounds source
// texels read as zero, matching the former fullscreen-triangle textureLoad.
struct PresentParams {
    width: uint,
    height: uint,
};

[ngpu_compute]
[numthreads(16, 16, 1)]
void cs_main(Interpolated<float4> source, DirectSpatial<float4> output,
             PresentParams params, ThreadId id) {
    if (id.x >= params.width || id.y >= params.height) {
        return;
    }
    output[id.xy] = source.Load(int3(int(id.x), int(id.y), 0));
}
