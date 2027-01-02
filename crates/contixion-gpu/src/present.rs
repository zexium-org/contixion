use ngpu::api::device::{Device, Queue};
use ngpu::api::encoder::{ComputePassDesc, PushWords, ResourceUse, TextureUse, WorkgroupCount};
use ngpu::api::pipeline::{AnySignature, ComputePipeline, ComputePipelineDesc};
use ngpu::api::resource::{ResourceAccess, TextureFormat};
use ngpu::api::shader::{ComputeStage, ShaderDesc};
use ngpu::api::surface::raw_window_handle::{HasDisplayHandle, HasWindowHandle};
use ngpu::api::surface::{
    PresentMode, Surface, SurfaceAlphaMode, SurfaceDesc, SurfaceFormatPreference,
};

use crate::{GpuError, Renderer};

/// Copies the `Renderer` output to a window surface, preferring a non-sRGB format.
/// `surface` borrows `target`, which is held here and dropped after it (field order).
pub struct Presenter<'d, W> {
    surface: Surface<'d, 'static>,
    device: Device<'d>,
    queue: Queue<'d>,
    pipeline: ComputePipeline<'d, AnySignature>,
    size: [u32; 2],
    // Must be dropped after `surface`; do not reorder.
    _target: W,
}

impl<'d, W> Presenter<'d, W>
where
    W: HasWindowHandle + HasDisplayHandle + 'static,
{
    /// Creates a `Presenter` for `target`, which it owns and keeps alive longer than the surface.
    /// `size` is in physical px.
    pub fn open(
        device: &Device<'d>,
        queue: &Queue<'d>,
        target: W,
        size: [u32; 2],
    ) -> Result<Self, GpuError> {
        let config = SurfaceDesc {
            label: None,
            present_mode: PresentMode::Fifo,
            depth_format: None,
            // Prefer a non-sRGB format since we write without color space conversion.
            format_preference: SurfaceFormatPreference::NonSrgb,
            alpha_mode: SurfaceAlphaMode::Opaque,
            initial_extent: None,
            frames_in_flight: None,
        };
        Self::new(device, queue, target, &config, size)
    }

    pub(crate) fn new(
        device: &Device<'d>,
        queue: &Queue<'d>,
        target: W,
        config: &SurfaceDesc<'_>,
        size: [u32; 2],
    ) -> Result<Self, GpuError> {
        // SAFETY: `target` moves into `Self::_target` and outlives `surface`: locals drop in
        // reverse order
        // on early failure, and field order does the same afterwards. `_target` is never exposed or
        // mutated,
        // and moving it does not change the native window handle.
        let borrowed: &'static W = unsafe { &*std::ptr::from_ref(&target) };
        let mut surface = Surface::new(device, queue, borrowed, config)?;
        surface.resize(size[0].max(1), size[1].max(1))?;
        let shader = device.create_shader_as::<ComputeStage>(&ShaderDesc {
            label: Some("present"),
            source: include_str!("shader/present.slang"),
            gpu_types: &[],
        })?;
        let pipeline = device.create_compute_pipeline(
            (),
            None,
            &ComputePipelineDesc {
                label: Some("present"),
                shader: &shader,
            },
        )?;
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
        self.surface
            .format()
            .map(TextureFormat::from)
            .unwrap_or_default()
    }

    /// 0 is rounded up to 1. The requested size is kept on failure so it can be retried.
    pub fn resize(&mut self, size: [u32; 2]) -> Result<(), GpuError> {
        self.size = size;
        Ok(self.surface.resize(size[0].max(1), size[1].max(1))?)
    }

    /// Returns `Ok(false)` without presenting if nothing is loaded. Call after `Renderer::draw`.
    /// On error (including an outdated or lost surface) the caller may `resize` and retry.
    pub fn present(&mut self, renderer: &Renderer<'d>) -> Result<bool, GpuError> {
        let Some(source) = renderer.target() else {
            return Ok(false);
        };
        let frame = self.surface.begin_frame().inspect_err(|error| {
            crate::trace::trace!("present: begin_frame failed: {error}");
        })?;
        // The frame image carries the acquired size; fall back to the requested size if a
        // backend ever reports 0 for it.
        let width = match frame.texture().width() {
            0 => self.size[0].max(1),
            width => width,
        };
        let height = match frame.texture().height() {
            0 => self.size[1].max(1),
            height => height,
        };
        let (Some(source_id), Some(output_id)) = (
            source.bindless_id(ResourceAccess::Read, 0),
            frame.texture().bindless_id(ResourceAccess::Write, 0),
        ) else {
            return Err(GpuError::MissingBindlessId("present"));
        };
        let groups =
            |count: u32| WorkgroupCount::from_u32(count).ok_or(GpuError::WorkgroupCount { count });
        let (x, y) = (groups(width.div_ceil(16))?, groups(height.div_ceil(16))?);
        let mut encoder = frame.encoder(&self.device);
        {
            let pass = encoder.begin_compute_pass(&ComputePassDesc {
                label: Some("present"),
            });
            let mut pass = pass.set_pipeline(&self.pipeline);
            // The source id has no frame borrow ('static), so it coerces to the frame's.
            pass.set_bindings(&[source_id, output_id], PushWords::new([width, height]));
            pass.declare_uses(&[ResourceUse::texture(
                source,
                TextureUse::COMPUTE_SAMPLED_READ,
            )]);
            pass.declare_surface_use(frame.texture(), TextureUse::COMPUTE_STORAGE_WRITE);
            pass.dispatch_workgroups(x, y, WorkgroupCount::ONE);
        }
        let commands = encoder.finish()?;
        let index = self.queue.submit([commands])?;
        let _ = frame.present(Some(index))?;
        Ok(true)
    }
}
