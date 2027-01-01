//! contixion-gpu: compute shader rendering pipeline on ngpu.
//!
//! Passes: `emit_glyph` (only when glyphs change), layout (per depth), clip, emit, bin, raster
//! (tiled).
//! Output is premultiplied alpha `Rgba8Unorm`.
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
pub use ngpu::api::{Device, Queue, Texture};
pub use present::Presenter;
#[cfg(feature = "test-support")]
#[doc(hidden)]
pub use renderer::{GlyphRaw, STAGES, pack_glyphs};
pub use renderer::{Renderer, RendererError};
