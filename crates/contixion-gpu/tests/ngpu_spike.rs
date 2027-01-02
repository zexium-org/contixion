//! ngpu migration spike: verifies the dependency, Slang fetch and CI (3 OSes + lavapipe) with the
//! production shape: dependent dispatches in one pass with barriers derived from `declare_uses`.

use std::num::NonZeroU32;

use ngpu::api::device::{AdapterRequestDesc, Device, Instance, Runtime, RuntimeDesc, SlotPolicy};
use ngpu::api::encoder::{
    BufferUse, CommandEncoderDesc, ComputePassDesc, PushWords, ResourceUse, WorkgroupCount,
};
use ngpu::api::error::Result;
use ngpu::api::pipeline::{AnySignature, ComputePipelineDesc};
use ngpu::api::resource::{
    BufferInitDesc, BufferSlice, BufferUsage, MemoryPlacement, ResourceAccess, ScatteredKind,
};
use ngpu::api::shader::{ComputeStage, ShaderDesc};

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

/// `None` (skip) without an adapter, unless `CONTIXION_REQUIRE_GPU=1`. The instance is kept
/// alive by the runtime's backend; it is returned only to outlive the test body.
fn runtime() -> Option<(Instance, Runtime)> {
    let attempt = (|| -> Result<(Instance, Runtime)> {
        let instance = Instance::new()?;
        let runtime = instance
            .request_adapter(&AdapterRequestDesc::default())?
            .request_runtime(&RuntimeDesc::default())?;
        Ok((instance, runtime))
    })();
    match attempt {
        Ok(pair) => Some(pair),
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
fn ngpu_clear_and_dependent_dispatches_in_one_pass() -> Result<()> {
    let Some((_instance, runtime)) = runtime() else {
        return Ok(());
    };

    Device::with(runtime, |device, queue| -> Result<()> {
        let input: Vec<u32> = (1..=WORDS).collect();
        let buffer = device
            .create_buffer_init_sync(
                SlotPolicy::Wait,
                &BufferInitDesc {
                    label: Some("ngpu_spike"),
                    contents: bytemuck::cast_slice(&input),
                    kind: ScatteredKind {
                        element_stride: NonZeroU32::new(4),
                        placement: MemoryPlacement::DeviceLocal,
                    },
                    usage: BufferUsage::COPY_SRC,
                },
            )?
            .erase_kind();
        let shader = device.create_shader_as::<ComputeStage>(&ShaderDesc {
            label: Some("ngpu_spike_double"),
            source: DOUBLE_SHADER,
            gpu_types: &[],
        })?;
        let pipeline: ngpu::api::pipeline::ComputePipeline<'_, AnySignature> = device
            .create_compute_pipeline(
                (),
                None,
                &ComputePipelineDesc {
                    label: Some("ngpu_spike_double"),
                    shader: &shader,
                },
            )?;
        let binding = buffer
            .bindless_id(ResourceAccess::ReadWrite)
            .expect("storage buffer has a UAV binding");

        let mut encoder = device.create_command_encoder(&CommandEncoderDesc {
            label: Some("ngpu_spike"),
        });
        let clear = BufferSlice::new(&buffer, 0, 16 * WORD_BYTES)?
            .try_aligned::<4>()
            .expect("16 words are 4-byte aligned");
        encoder.clear_buffer(&clear);
        {
            let pass = encoder.begin_compute_pass(&ComputePassDesc {
                label: Some("ngpu_spike"),
            });
            let mut pass = pass.set_pipeline(&pipeline);
            pass.set_bindings(&[binding], PushWords::EMPTY);
            for _ in 0..2 {
                pass.declare_uses(&[ResourceUse::buffer(
                    &buffer,
                    BufferUse::COMPUTE_STORAGE_WRITE,
                )]);
                pass.dispatch_workgroups(
                    WorkgroupCount::ONE,
                    WorkgroupCount::ONE,
                    WorkgroupCount::ONE,
                );
            }
        }
        let _ = queue.submit([encoder.finish()?])?;

        let mut words = vec![0u32; WORDS as usize];
        queue.read_buffer(&buffer, 0, bytemuck::cast_slice_mut(&mut words))?;

        let mut expected: Vec<u32> = input.iter().map(|v| v * 4).collect();
        expected[..16].fill(0);
        assert_eq!(words, expected);
        Ok(())
    })?
}
