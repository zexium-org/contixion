//! contixion-gpu: ngpu による Compute Shader 描画パイプライン。
//!
//! パス: (グリフ変更時のみ) `emit_glyph` → layout (深さごと) → clip → emit → bin → raster (タイル分割)。
//! `emit_glyph` は 32 B の `GlyphRaw` を 176 B の描画命令へ展開する。
//! 出力は `Rgba8Unorm` の premultiplied alpha。`Presenter` が Surface へ転送する。
#![allow(
    clippy::multiple_crate_versions,
    reason = "上流依存 (winit・ngpu・fontique 等) の重複版数で、本 crate では解消できない"
)]

mod context;
mod num;
mod present;
mod renderer;
mod trace;

pub use context::{Gpu, GpuError};
pub use ngpu::api::{Device, Queue, Texture};
pub use present::Presenter;
#[cfg(feature = "test-support")]
#[doc(hidden)]
pub use renderer::{GlyphRaw, STAGES, pack_glyphs};
pub use renderer::{Renderer, RendererError};
