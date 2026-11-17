//! contixion-gpu: wgpu による Compute Shader 描画パイプライン。
//!
//! パス: layout (深さごと) → clip → emit → raster (タイル分割)。
//! 出力は `Rgba8Unorm` の premultiplied alpha。`Presenter` が Surface へ転送する。
#![allow(
    clippy::multiple_crate_versions,
    reason = "上流依存 (winit・wgpu・fontique 等) の重複版数で、本 crate では解消できない"
)]

mod context;
mod num;
mod present;
mod renderer;

pub use context::{Gpu, GpuError};
pub use present::Presenter;
#[cfg(feature = "test")]
pub use renderer::{DrawCmd, STAGES, interleave};
pub use renderer::{Renderer, RendererError};
