//! `TreeView` ウィジェット (SDD 準拠)。ホストが平坦化した可視行だけを受け取り、`visible_range` の行だけを生成する (D5)。
//!
//! 選択方式は `selection` が保持し、`options.selection_mode` は使わない (SDD に `None` がない)。`options` の他の項目は未対応。
//!
//! 状態: `expanded` は展開中の id、`rows` は可視行 (`SetRows` で更新)、`selection` は id の選択、`focused` は id。
//! `expanded` と `selection` は行が不可視になっても保持する。範囲選択と全選択の対象は `rows` (可視行) のみ。
//!
//! ホストは展開状態が変わる Action (`Toggle`, `Expand`, `Collapse`, `Left`, `Right`) の後に `expanded` から
//! 可視行を平坦化し直して `SetRows` を送る。`Left` と `Right` は直前の `rows` に対して動く。
//!
//! 寸法: 行高は `tree-view-minimum-height`、最小幅は `tree-view-minimum-width`、階層の字下げは `tree-view-level-increment`、
//! 開閉記号の領域は `tree-view-disclosure-indicator-width`。選択面は `tree-view-selected-row-background-default`。
//!
//! アクセシビリティ: 範囲外の行はツリーに含まれない。`item_node` が `level` (深さ)、`expanded`、`position_in_set` と
//! `size_of_set` (どちらも可視行に対する値) を出力する。

mod action;
mod state;
#[cfg(test)]
mod tests;

pub use action::{TreeView, TreeViewAction};
pub use state::{TreeRowMeta, TreeViewPart, TreeViewState};
