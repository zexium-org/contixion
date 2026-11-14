//! contixion-text: フォント解決・シェーピング・グリフ。
//!
//! - フォント解決: fontique が 3 OS のシステムフォント列挙とスクリプト別フォールバックを行う。
//! - シェーピング: UAX #9 (unicode-bidi) → スクリプト・フォント単位の分割 → harfrust。行分割は UAX #14。
//! - グリフ: CPU でラスタライズし R8 アトラスへ詰める。位置は 1/4 px、`wght` は 1/16 に量子化してキャッシュする。
//!   2 方式の測定結果は PLAN.md §16 に記録する。
//! - アイコン: `contixion-icons` のパスを CPU でラスタライズし、グリフと同じアトラスへ詰める。

mod fonts;
mod icon;
mod scene;
mod shape;

#[cfg(feature = "sample")]
pub mod sample;

pub use fonts::{FontError, FontId, FontSystem};
pub use scene::{Atlas, GlyphInstance, Scene, SceneError};
pub use shape::{ShapedGlyph, ShapedLine, Shaper, TextError, TextStyle};
