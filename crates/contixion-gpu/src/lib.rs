//! contixion-gpu: wgpu による Compute Shader 描画パイプライン。
//!
//! パス: layout (深さごと) → clip → emit → raster (タイル分割)。
//! 出力は `Rgba8Unorm` の premultiplied alpha。`Presenter` が Surface へ転送する。

mod context;
mod present;
mod renderer;

pub use context::{Gpu, GpuError};
pub use present::Presenter;
pub use renderer::{DrawCmd, Frame, Renderer, STAGES, interleave};
