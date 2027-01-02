use ngpu::api::device::{AdapterInfo, AdapterRequestDesc, Device, Instance, Queue, RuntimeDesc};
use ngpu::api::error::NgpuError;
use ngpu::api::surface::raw_window_handle::{HasDisplayHandle, HasWindowHandle};
use ngpu::api::surface::{PresentMode, SurfaceAlphaMode, SurfaceDesc, SurfaceFormatPreference};

use crate::Presenter;
use crate::trace::trace;

#[derive(Debug, thiserror::Error)]
pub enum GpuError {
    #[error("cannot get the bindless id of {0}")]
    MissingBindlessId(&'static str),
    #[error("workgroup count {count} exceeds the per-dimension limit")]
    WorkgroupCount { count: u32 },
    #[error(transparent)]
    Ngpu(#[from] NgpuError),
}

/// A device and its queue, branded `'d` by [`Gpu::with`].
pub struct Gpu<'d> {
    pub adapter_info: AdapterInfo,
    pub device: Device<'d>,
    pub queue: Queue<'d>,
    _instance: Instance,
}

impl Gpu<'_> {
    /// The only entry point: requests an adapter and runtime, then runs `f` with a fresh brand
    /// `'d`. Every resource created inside carries `'d`, and no branded value can escape.
    pub fn with<R>(f: impl for<'d> FnOnce(Gpu<'d>) -> R) -> Result<R, GpuError> {
        // Diagnostics: shows from one CI log whether the ICD setting applied and where adapter
        // lookup failed.
        for key in [
            "VK_ICD_FILENAMES",
            "VK_DRIVER_FILES",
            "VK_LAYER_PATH",
            "VK_INSTANCE_LAYERS",
            "DISPLAY",
            "HOME",
        ] {
            trace!("request: env {key}={:?}", std::env::var_os(key));
        }
        let instance = Instance::new().inspect_err(|e| {
            trace!("request: instance creation failed: {e}");
        })?;
        trace!("request: instance created, requesting adapter");
        let adapter = instance
            .request_adapter(&AdapterRequestDesc::default())
            .inspect_err(|e| {
                trace!("request: adapter request failed: {e}");
            })?;
        let adapter_info = adapter.get_info();
        trace!("request: adapter {adapter_info:?}");
        trace!("request: requesting runtime");
        let runtime = adapter
            .request_runtime(&RuntimeDesc::default())
            .inspect_err(|e| {
                trace!("request: runtime request failed: {e}");
            })?;
        trace!("request: runtime acquired");
        Ok(Device::with(runtime, |device, queue| {
            f(Gpu {
                adapter_info,
                device,
                queue,
                _instance: instance,
            })
        })?)
    }
}

impl<'d> Gpu<'d> {
    /// Creates a `Presenter` for `target`, which it owns and keeps alive longer than the surface.
    /// `size` is in physical px.
    pub fn presenter<W>(&self, target: W, size: [u32; 2]) -> Result<Presenter<'d, W>, GpuError>
    where
        W: HasWindowHandle + HasDisplayHandle + 'static,
    {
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
        Presenter::new(&self.device, &self.queue, target, &config, size)
    }
}
