use ngpu::api::raw_window_handle::{HasDisplayHandle, HasWindowHandle};
use ngpu::api::{
    Access, ComputePipeline, ComputePipelineDesc, Device, Queue, ResourceAccess, ResourceUse,
    ShaderDesc, Surface, SurfaceConfig, TextureFormat,
};

use crate::{GpuError, Renderer};

/// Copies the `Renderer` output to a window surface, preferring a non-sRGB format.
/// `surface` borrows `target`, which is held here and dropped after it (field order).
pub struct Presenter<W> {
    surface: Surface<'static>,
    device: Device,
    queue: Queue,
    pipeline: ComputePipeline,
    size: [u32; 2],
    // Must be dropped after `surface`; do not reorder.
    _target: W,
}

impl<W> Presenter<W>
where
    W: HasWindowHandle + HasDisplayHandle + 'static,
{
    pub(crate) fn new(
        device: &Device,
        queue: &Queue,
        target: W,
        config: &SurfaceConfig,
        size: [u32; 2],
    ) -> Result<Self, GpuError> {
        // SAFETY: `target` moves into `Self::_target` and outlives `surface`: locals drop in
        // reverse order
        // on early failure, and field order does the same afterwards. `_target` is never exposed or
        // mutated,
        // and moving it does not change the native window handle.
        let borrowed: &'static W = unsafe { &*std::ptr::from_ref(&target) };
        let surface = Surface::new(device, queue, borrowed, config)?;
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
            _target: target,
        })
    }

    #[must_use]
    pub fn format(&self) -> TextureFormat {
        self.surface.format().unwrap_or_default()
    }

    /// 0 is rounded up to 1. The requested size is kept on failure so it can be retried.
    pub fn resize(&mut self, size: [u32; 2]) -> Result<(), GpuError> {
        self.size = size;
        Ok(self.surface.resize(size[0].max(1), size[1].max(1))?)
    }

    /// Returns `Ok(false)` without presenting if nothing is loaded. Call after `Renderer::draw`.
    /// On error (including an outdated or lost surface) the caller may `resize` and retry.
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
