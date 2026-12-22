use crate::Presenter;
use crate::trace::trace;

#[derive(Debug, thiserror::Error)]
pub enum GpuError {
    #[error("no adapter: {0}")]
    Adapter(#[from] wgpu::RequestAdapterError),
    #[error("device request failed: {0}")]
    Device(#[from] wgpu::RequestDeviceError),
    #[error("surface creation failed: {0}")]
    Surface(#[from] wgpu::CreateSurfaceError),
    #[error("surface is not supported by the adapter")]
    SurfaceUnsupported,
}

pub struct Gpu {
    pub adapter_info: wgpu::AdapterInfo,
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
}

impl Gpu {
    /// 環境変数 (`WGPU_BACKEND` 等) を反映してアダプタとデバイスを取得する。
    ///
    /// # Errors
    ///
    /// アダプタまたはデバイスを取得できない場合 `GpuError` を返す。
    pub async fn request() -> Result<Self, GpuError> {
        let instance =
            wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
        trace!("request: instance created, requesting adapter");
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions::default())
            .await?;
        trace!("request: adapter {:?}", adapter.get_info());
        Self::from_adapter(&adapter).await
    }

    /// `target` (ウィンドウ) に表示できるアダプタを選び、`Presenter` を作る。`size` は物理 px。
    ///
    /// # Errors
    ///
    /// Surface の作成、アダプタまたはデバイスの取得に失敗した場合 `GpuError` を返す。
    pub async fn request_with_surface(
        target: impl Into<wgpu::SurfaceTarget<'static>>,
        size: [u32; 2],
    ) -> Result<(Self, Presenter), GpuError> {
        let instance =
            wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
        let surface = instance.create_surface(target)?;
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                compatible_surface: Some(&surface),
                ..Default::default()
            })
            .await?;
        let gpu = Self::from_adapter(&adapter).await?;
        let presenter = Presenter::new(
            surface,
            &adapter,
            gpu.device.clone(),
            gpu.queue.clone(),
            size,
        )?;
        Ok((gpu, presenter))
    }

    async fn from_adapter(adapter: &wgpu::Adapter) -> Result<Self, GpuError> {
        trace!("from_adapter: requesting device");
        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor::default())
            .await?;
        trace!("from_adapter: device acquired");
        crate::trace::install_handlers(&device);
        Ok(Self {
            adapter_info: adapter.get_info(),
            device,
            queue,
        })
    }
}
