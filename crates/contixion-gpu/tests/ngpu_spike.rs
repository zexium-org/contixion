//! ngpu 移行 Phase 1 スパイク。wgpu 経路は無傷のまま、ngpu の依存・Slang 取得・
//! CI 経路（3OS + lavapipe）と最小実行形を検証する。
//!
//! 検証する形は移行後の本番形そのもの: 1 pass 内の依存 dispatch 列を
//! `declare_uses` で宣言し、バリアは submit 時の導出に任せる。明示 barrier は
//! 使わない（計画書 §7 の判定）。`clear_buffer` の native fill も含める。
//!
//! アダプタがない環境では `CONTIXION_REQUIRE_GPU=1` のとき失敗、未設定のとき skip。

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

/// clear → dispatch → dispatch（依存あり）を 1 pass で流し、読み戻して検証する。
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
    // 先頭 16 word を native fill でゼロ化する（tile_count/stats ゼロ化の代替形）。
    encoder.clear_buffer(&buffer, 0, Some(16 * WORD_BYTES));
    {
        let mut pass = encoder.begin_compute_pass(Some("ngpu_spike"));
        pass.set_pipeline(&pipeline);
        pass.set_bindings(&[binding], &[]);
        // 2 回の依存 dispatch。declare_uses の宣言から段間バリアが導出される。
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
