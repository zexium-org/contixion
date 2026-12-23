use ngpu::api::raw_window_handle::{HasDisplayHandle, HasWindowHandle};
use ngpu::api::{
    Access, ComputePipeline, ComputePipelineDesc, Device, Queue, ResourceAccess, ResourceUse,
    ShaderDesc, Surface, SurfaceConfig, TextureFormat,
};

use crate::{GpuError, Renderer};

/// `Renderer` の描画結果をウィンドウの Surface へ転送する。
/// 描画結果は色空間変換なしで書き込むため、sRGB でない形式を優先する
/// (`SurfaceFormatPreference::NonSrgb`、context.rs)。
pub struct Presenter {
    surface: Surface,
    device: Device,
    queue: Queue,
    pipeline: ComputePipeline,
    size: [u32; 2],
}

impl Presenter {
    pub(crate) fn new<W>(
        device: &Device,
        queue: &Queue,
        target: &W,
        config: &SurfaceConfig,
        size: [u32; 2],
    ) -> Result<Self, GpuError>
    where
        W: HasWindowHandle + HasDisplayHandle,
    {
        let surface = Surface::new(device, queue, target, config)?;
        surface.resize(size[0].max(1), size[1].max(1))?;
        let shader = device.create_shader(&ShaderDesc {
            label: Some("present"),
            source: include_str!("shader/present.slang"),
            gpu_types: &[],
        })?;
        let pipeline = device.create_compute_pipeline(&ComputePipelineDesc {
            label: Some("present"),
            shader: &shader,
        })?;
        Ok(Self {
            surface,
            device: device.clone(),
            queue: queue.clone(),
            pipeline,
            size,
        })
    }

    #[must_use]
    pub fn format(&self) -> TextureFormat {
        self.surface.format().unwrap_or_default()
    }

    /// Surface のサイズを変える。0 は 1 に切り上げる。
    pub fn resize(&mut self, size: [u32; 2]) {
        self.size = size;
        let _ = self.surface.resize(size[0].max(1), size[1].max(1));
    }

    /// `renderer` の最新の描画結果を表示する。表示した場合は `true`。
    /// Surface が古い・失われた・隠れている場合は `false`。
    /// `Renderer::draw` の後に呼ぶ。
    pub fn present(&mut self, renderer: &Renderer) -> bool {
        let Some(source) = renderer.target() else {
            return false;
        };
        let frame = match self.surface.begin_frame() {
            Ok(frame) => frame,
            Err(error) => {
                crate::trace::trace!("present: begin_frame failed: {error}");
                return false;
            }
        };
        let (width, height) = self
            .surface
            .size()
            .unwrap_or((self.size[0].max(1), self.size[1].max(1)));
        let (Some(source_id), Some(output_id)) = (
            source.bindless_id(ResourceAccess::Read, 0),
            frame.texture().bindless_id(ResourceAccess::Write, 0),
        ) else {
            return false;
        };
        let mut encoder = self.device.create_command_encoder(Some("present"));
        {
            let mut pass = encoder.begin_compute_pass(Some("present"));
            pass.set_pipeline(&self.pipeline);
            pass.set_bindings(&[source_id, output_id], &[width, height]);
            pass.declare_uses(&[
                ResourceUse::texture(source, Access::READ | Access::SAMPLED),
                ResourceUse::texture(frame.texture(), Access::Write),
            ]);
            pass.dispatch_workgroups(width.div_ceil(16), height.div_ceil(16), 1);
        }
        let Ok(commands) = encoder.finish() else {
            return false;
        };
        let Ok(index) = self.queue.submit([commands]) else {
            return false;
        };
        frame.present(Some(index)).is_ok()
    }
}
