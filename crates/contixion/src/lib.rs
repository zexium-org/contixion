//! contixion: Rust 製 GUI クレート (再エクスポート)。
#![allow(
    clippy::multiple_crate_versions,
    reason = "上流依存 (winit・wgpu・fontique 等) の重複版数で、本 crate では解消できない"
)]

pub use contixion_core as core;
pub use contixion_input as input;
pub use contixion_layout as layout;
pub use contixion_macros::{Lens, Prism};
pub use contixion_runtime as runtime;
pub use contixion_text as text;
pub use contixion_tokens as tokens;
pub use contixion_widgets as widgets;

#[cfg(feature = "gpu")]
pub use contixion_gpu as gpu;

#[cfg(feature = "platform")]
pub use contixion_platform as platform;
