use ngpu::api::raw_window_handle::{HasDisplayHandle, HasWindowHandle};
use ngpu::api::{
    AdapterInfo, Device, Instance, NgpuError, PresentMode, Queue, RequestAdapterOptions,
    RuntimeDescriptor, SurfaceAlphaMode, SurfaceConfig, SurfaceFormatPreference,
};

use crate::Presenter;
use crate::trace::trace;

#[derive(Debug, thiserror::Error)]
pub enum GpuError {
    #[error("cannot get the bindless id of {0}")]
    MissingBindlessId(&'static str),
    #[error(transparent)]
    Ngpu(#[from] NgpuError),
}

pub struct Gpu {
    pub adapter_info: AdapterInfo,
    pub device: Device,
    pub queue: Queue,
    _instance: Instance,
}

impl Gpu {
    pub fn request() -> Result<Self, GpuError> {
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
            .request_adapter(&RequestAdapterOptions::default())
            .inspect_err(|e| {
                trace!("request: adapter request failed: {e}");
            })?;
        trace!("request: adapter {:?}", adapter.get_info());
        Self::from_adapter(instance, &adapter)
    }

    /// Creates a `Presenter` for `target`, which it owns and keeps alive longer than the surface.
    /// `size` is in physical px.
    pub fn request_with_surface<W>(
        target: W,
        size: [u32; 2],
    ) -> Result<(Self, Presenter<W>), GpuError>
    where
        W: HasWindowHandle + HasDisplayHandle + 'static,
    {
        let gpu = Self::request()?;
        let config = SurfaceConfig {
            present_mode: PresentMode::Fifo,
            depth_format: None,
            // Prefer a non-sRGB format since we write without color space conversion.
            format_preference: SurfaceFormatPreference::NonSrgb,
            alpha_mode: SurfaceAlphaMode::Opaque,
        };
        let presenter = Presenter::new(&gpu.device, &gpu.queue, target, &config, size)?;
        Ok((gpu, presenter))
    }

    fn from_adapter(instance: Instance, adapter: &ngpu::api::Adapter) -> Result<Self, GpuError> {
        trace!("from_adapter: requesting device");
        let runtime = adapter
            .request_runtime(&RuntimeDescriptor::default())
            .inspect_err(|e| {
                trace!("from_adapter: runtime request failed: {e}");
            })?;
        let (device, queue) = Device::new(runtime).inspect_err(|e| {
            trace!("from_adapter: device creation failed: {e}");
        })?;
        trace!("from_adapter: device acquired");
        Ok(Self {
            adapter_info: adapter.get_info(),
            device,
            queue,
            _instance: instance,
        })
    }
}
