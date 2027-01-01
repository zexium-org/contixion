//! contixion: a GUI crate in Rust (re-exports).
#![allow(
    clippy::multiple_crate_versions,
    reason = "duplicate versions come from upstream dependencies (winit, ngpu, fontique, ...) and cannot be fixed here"
)]

pub use contixion_core as core;
pub use contixion_design_data as design_data;
pub use contixion_icons as icons;
pub use contixion_input as input;
pub use contixion_layout as layout;
pub use contixion_macros::{Lens, Prism};
pub use contixion_runtime as runtime;
pub use contixion_text as text;
pub use contixion_widgets_core as widgets_core;
pub mod canvas;
pub mod host;
pub mod item;
pub mod overlay;
pub mod pointer;
pub mod popup;
pub mod text_edit;
pub mod virtual_list;
pub mod widget;
pub use contixion_widgets::{num, tokens};

pub mod widgets {
    pub use contixion_widgets::*;
    pub use contixion_widgets_extras::*;
}

#[cfg(feature = "gpu")]
pub use contixion_gpu as gpu;

#[cfg(feature = "platform")]
pub use contixion_platform as platform;

#[cfg(all(feature = "gpu", feature = "platform"))]
pub mod app;

#[cfg(all(feature = "gpu", feature = "platform"))]
pub mod editing;

#[cfg(all(feature = "gpu", feature = "platform"))]
pub mod shell;
