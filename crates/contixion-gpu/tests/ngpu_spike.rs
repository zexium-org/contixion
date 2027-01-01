//! ngpu migration spike: verifies the dependency, Slang fetch and CI (3 OSes + lavapipe) with the
//! production shape: dependent dispatches in one pass with barriers derived from `declare_uses`.

use ngpu::api::{
    Access, BufferFlags, BufferInitDesc, BufferKind, ComputePipelineDesc, Device, Instance, Queue,
    RequestAdapterOptions, ResourceAccess, ResourceUse, RuntimeDescriptor, ShaderDesc,
};

const WORDS: u32 = 64;
const WORD_BYTES: u64 = 4;

const DOUBLE_SHADER: &str = r"
import ngpu_std;

[ngpu_compute]
[numthreads(64, 1, 1)]
void cs_main(Scattered<uint> data, ThreadId id) {
    data[id.x] = data[id.x] * 2;
}
";

struct Gpu {
    device: Device,
    queue: Queue,
    _instance: Instance,
}

fn gpu() -> Option<Gpu> {
    let attempt = (|| -> ngpu::api::Result<Gpu> {
        let instance = Instance::new()?;
        let runtime = instance
            .request_adapter(&RequestAdapterOptions::default())?
            .request_runtime(&RuntimeDescriptor::default())?;
        let (device, queue) = Device::new(runtime)?;
        Ok(Gpu {
            device,
            queue,
            _instance: instance,
        })
    })();
    match attempt {
        Ok(gpu) => Some(gpu),
        Err(e) => {
            assert!(
                std::env::var_os("CONTIXION_REQUIRE_GPU").is_none(),
                "no ngpu adapter: {e}"
            );
            eprintln!("skip: no ngpu adapter: {e}");
            None
        }
    }
}

#[test]
fn ngpu_clear_and_dependent_dispatches_in_one_pass() -> ngpu::api::Result<()> {
    let Some(gpu) = gpu() else {
        return Ok(());
    };

    let input: Vec<u32> = (1..=WORDS).collect();
    let buffer = gpu.device.create_buffer_init(&BufferInitDesc {
        label: Some("ngpu_spike"),
        contents: bytemuck::cast_slice(&input),
        kind: BufferKind::Scattered,
        element_stride: Some(4),
        flags: BufferFlags::COPY_SRC,
    })?;
    let shader = gpu.device.create_shader(&ShaderDesc {
        label: Some("ngpu_spike_double"),
        source: DOUBLE_SHADER,
        gpu_types: &[],
    })?;
    let pipeline = gpu.device.create_compute_pipeline(&ComputePipelineDesc {
        label: Some("ngpu_spike_double"),
        shader: &shader,
    })?;
    let binding = buffer
        .bindless_id(ResourceAccess::ReadWrite)
        .expect("storage buffer has a UAV binding");

    let mut encoder = gpu.device.create_command_encoder(Some("ngpu_spike"));
    encoder.clear_buffer(&buffer, 0, Some(16 * WORD_BYTES));
    {
        let mut pass = encoder.begin_compute_pass(Some("ngpu_spike"));
        pass.set_pipeline(&pipeline);
        pass.set_bindings(&[binding], &[]);
        for _ in 0..2 {
            pass.declare_uses(&[ResourceUse::buffer(&buffer, Access::READ | Access::WRITE)]);
            pass.dispatch_workgroups(1, 1, 1);
        }
    }
    gpu.queue.submit([encoder.finish()?])?;

    let mut words = vec![0u32; WORDS as usize];
    gpu.queue
        .read_buffer(&buffer, 0, bytemuck::cast_slice_mut(&mut words))?;

    let mut expected: Vec<u32> = input.iter().map(|v| v * 4).collect();
    expected[..16].fill(0);
    assert_eq!(words, expected);
    Ok(())
}
