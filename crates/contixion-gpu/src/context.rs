use ngpu::api::raw_window_handle::{HasDisplayHandle, HasWindowHandle};
use ngpu::api::{
    AdapterInfo, Device, Instance, NgpuError, PresentMode, Queue, RequestAdapterOptions,
    RuntimeDescriptor, SurfaceAlphaMode, SurfaceConfig, SurfaceFormatPreference,
};

use crate::Presenter;
use crate::trace::trace;

#[derive(Debug, thiserror::Error)]
pub enum GpuError {
    #[error("{0} の bindless id を取得できない")]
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
    /// アダプタとデバイスを取得する (同期)。
    ///
    /// # Errors
    ///
    /// アダプタまたはデバイスを取得できない場合 `GpuError` を返す。
    pub fn request() -> Result<Self, GpuError> {
        // 診断: CI (lavapipe コンテナ) でアダプタ取得に失敗する際、
        // ICD 指定が効いているか・どの段階で落ちたかをログ 1 本で判別する。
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

    /// `target` (ウィンドウを所有する型。`Window` の複製等) へ表示する
    /// `Presenter` を作る。`size` は物理 px。所有権は `Presenter` へ移り、
    /// Surface より長く保持される。
    ///
    /// # Errors
    ///
    /// Surface の作成、アダプタまたはデバイスの取得に失敗した場合 `GpuError` を返す。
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
            // 色空間変換なしで書き込むため sRGB でない形式を優先する。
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
