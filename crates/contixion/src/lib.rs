//! contixion: Rust 製 GUI クレート (再エクスポート)。
#![allow(
    clippy::multiple_crate_versions,
    reason = "上流依存 (winit・ngpu・fontique 等) の重複版数で、本 crate では解消できない"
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

/// SDD 定義の部品 (`contixion_widgets`) と SDD 定義外の部品 (`contixion_widgets_extras`) をまとめて公開する。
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
