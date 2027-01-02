//! contixion-text: font resolution, shaping and glyphs.
//!
//! - Fonts: fontique enumeration and per-script fallback.
//! - Shaping: UAX #9, script/font runs, harfrust; line breaking by UAX #14.
//! - Glyphs: rasterized on the CPU into an R8 atlas, positions quantized to 1/4 px, `wght` to 1/16.
#![allow(
    clippy::multiple_crate_versions,
    reason = "the read-fonts 0.41 (fontique) / 0.46 (swash) duplication is upstream and cannot be fixed here"
)]

mod fonts;
mod icon;
mod lines;
mod num;
mod scene;
mod shape;

pub use fonts::{FontError, FontId, FontSystem};
pub use lines::{LineMap, Vertical};
pub use scene::{Atlas, AtlasPage, GlyphInstance, Scene, SceneError, max_pages_for};
pub use shape::{ShapedGlyph, ShapedLine, Shaper, TextError, TextStyle};
