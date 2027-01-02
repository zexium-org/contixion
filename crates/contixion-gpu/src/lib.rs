//! contixion-gpu: compute shader rendering pipeline on ngpu.
//!
//! Passes: `emit_glyph` (only when glyphs change), layout (per depth), clip, emit, bin, raster
//! (tiled).
//! Output is premultiplied alpha `Rgba8Unorm`.
//!
//! Every GPU type carries the device brand `'d` issued by [`Gpu::with`]: resources from another
//! device cannot be expressed, and no branded value escapes the closure.
#![allow(
    clippy::multiple_crate_versions,
    reason = "duplicate versions come from upstream dependencies (winit, ngpu, fontique, ...) and cannot be fixed here"
)]

mod context;
mod num;
mod present;
mod renderer;
mod trace;

pub use context::{Gpu, GpuError};
pub use ngpu::api::device::{Device, Queue};
pub use ngpu::api::resource::{AnyTextureKind, Texture};
pub use present::Presenter;
#[cfg(feature = "test-support")]
#[doc(hidden)]
pub use renderer::{GlyphRaw, STAGES, pack_glyphs};
pub use renderer::{Renderer, RendererError};
