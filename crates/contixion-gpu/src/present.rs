use ngpu::api::raw_window_handle::{HasDisplayHandle, HasWindowHandle};
use ngpu::api::{
    Access, ComputePipeline, ComputePipelineDesc, Device, Queue, ResourceAccess, ResourceUse,
    ShaderDesc, Surface, SurfaceConfig, TextureFormat,
};

use crate::{GpuError, Renderer};

/// `Renderer` の描画結果をウィンドウの Surface へ転送する。
/// 描画結果は色空間変換なしで書き込むため、sRGB でない形式を優先する
/// (`SurfaceFormatPreference::NonSrgb`、context.rs)。
pub struct Presenter<'static> {
    surface: Surface<'static>,
    device: Device,
    queue: Queue,
    pipeline: ComputePipeline,
    size: [u32; 2],
}

impl Presenter<'static> {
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
    ///
    /// # Errors
    ///
    /// Surface のサイズ変更に失敗した場合 `GpuError` を返す。
    /// 失敗しても次回の `present` や `resize` で再試行できるよう、要求サイズは保持する。
    pub fn resize(&mut self, size: [u32; 2]) -> Result<(), GpuError> {
        self.size = size;
        Ok(self.surface.resize(size[0].max(1), size[1].max(1))?)
    }

    /// `renderer` の最新の描画結果を表示する。表示した場合は `Ok(true)`。
    /// `renderer` が未 `load` の場合は表示せず `Ok(false)`。
    /// `Renderer::draw` の後に呼ぶ。
    ///
    /// # Errors
    ///
    /// Surface のフレーム取得・提出・表示、bindless id の取得に失敗した場合
    /// `GpuError` を返す。Surface が古い・失われた場合もここに含まれる。
    /// 呼び出し側は `resize` して再試行するか、表示を諦めるか決める。
    pub fn present(&mut self, renderer: &Renderer) -> Result<bool, GpuError> {
        let Some(source) = renderer.target() else {
            return Ok(false);
        };
        let frame = self.surface.begin_frame().inspect_err(|error| {
            crate::trace::trace!("present: begin_frame failed: {error}");
        })?;
        let (width, height) = self
            .surface
            .size()
            .unwrap_or((self.size[0].max(1), self.size[1].max(1)));
        let (Some(source_id), Some(output_id)) = (
            source.bindless_id(ResourceAccess::Read, 0),
            frame.texture().bindless_id(ResourceAccess::Write, 0),
        ) else {
            return Err(GpuError::MissingBindlessId("present"));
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
        let commands = encoder.finish()?;
        let index = self.queue.submit([commands])?;
        frame.present(Some(index))?;
        Ok(true)
    }
}
