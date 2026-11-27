//! contixion-text: フォント解決・シェーピング・グリフ。
//!
//! - フォント解決: fontique が 3 OS のシステムフォント列挙とスクリプト別フォールバックを行う。
//! - シェーピング: UAX #9 (unicode-bidi) → スクリプト・フォント単位の分割 → harfrust。行分割は UAX #14。
//!   数字・記号だけの行は直接配置、印字可能 ASCII の行は空白区切りの単語キャッシュ、
//!   多数の行は `Shaper::shape_many` で並列に処理する。
//! - グリフ: CPU でラスタライズし R8 アトラスへ詰める。位置は 1/4 px、`wght` は 1/16 に量子化してキャッシュする。
//!   2 方式の測定結果は PLAN.md §16 に記録する。
//! - 事前ベイク: `Scene::push_baked` は固定で頻出する短い行を 1 枚のアトラス画像として出す。
//! - アイコン: `contixion-icons` のパスを CPU でラスタライズし、グリフと同じアトラスへ詰める。
#![allow(
    clippy::multiple_crate_versions,
    reason = "read-fonts 0.41 (fontique) と 0.46 (swash) の重複は上流依存で、本 crate では解消できない"
)]

mod fonts;
mod icon;
mod lines;
mod num;
mod scene;
mod shape;

pub use fonts::{FontError, FontId, FontSystem};
pub use lines::{LineMap, Vertical};
pub use scene::{Atlas, GlyphInstance, Scene, SceneError};
pub use shape::{ShapedGlyph, ShapedLine, Shaper, TextError, TextStyle};
