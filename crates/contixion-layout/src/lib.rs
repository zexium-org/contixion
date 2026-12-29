//! contixion-layout: UI ツリー、レイアウト入力 (GPU バッファ形式)、CPU 参照実装。
//!
//! 配置規則:
//! - 自然サイズ (子→親): `size` が `AUTO` でなければ `size`、`AUTO` なら内容 + padding + border。`min`, `max` で制限する。
//! - 位置 (親→子): 子の矩形は親の内側 (border + padding の内側) に置く。
//! - Stack の主軸サイズ: 基準値 (`basis` または自然サイズ) に、余白は `grow` 比、不足は `shrink` × 基準値の比で配分し、`min`, `max` で制限する。
//! - 根のサイズ: `size` が `AUTO` ならビューポート。位置は (0, 0)。

mod cpu;
mod node;
mod tree;

pub use cpu::{Layout, clip, compute, layout};
pub use node::{
    AUTO, Align, Axis, ClipRect, FillSource, Justify, LayoutKind, LayoutNode, LayoutRect, NONE,
    Paint,
};
pub use tree::{NodeId, Tree, TreeBuilder, TreeError};
