//! `ActionGroup` ウィジェット (SDD 準拠)。`ToggleButtonGroup` と `ActionButtonGroup` (S2) は同じ状態型と Reducer を使い、
//! `selects` の既定値だけが異なる。
//!
//! 項目は `ActionButtonState` (F9)。選択は `Selection<usize>` が所有し、項目の `selected` は描画時に導出する。
//! フォーカスは `focused_index` が所有し、項目の `focused` は描画時に導出する。
//!
//! roving focus: 進行方向のキーで `focused_index` を有効な項目へ移す。端では止まる (SDD `traversal.wrap` は偽)。
//! disabled 項目は飛ばす。
//!
//! `overflowMode` が `collapse` のとき、幅に収まらない項目を overflow ボタンのメニューへ畳む
//! (`ToggleOverflowMenu` で開閉、`is_menu_open` が `aria-expanded`、ボタンは `aria-haspopup="menu"`)。
//! 通常の `view(theme, scale)` には利用可能幅が無いため、判定はホストが幅とテキスト測定を渡す
//! `fit` (状態へ記録) か `view_with` (その場で判定) で行う (`ListView::view_with`・
//! `MenuState::levels` と同じ方式)。項目幅は項目の `View` を仮の親へ置いて測る (`Menu` の probe と同じ)。
//! 全部収まればボタンは描かず、メニューも開かない。判定前 (`visible_count` が `None`) は
//! 全項目とボタンを描き、メニューにも全項目を入れる。`vertical` は幅で畳まない。
//! 水平は `ArrowRight` / `ArrowLeft`、`vertical` は `ArrowDown` / `ArrowUp`。`Home` / `End` は最初と最後の有効項目。
//!
//! `compact` の外観: 項目間を 0 px にし、隣接する角の丸めを 0 にする。丸めは先頭項目の先端側と末尾項目の終端側だけに残す
//! (`Paint` の角丸は [左上, 右上, 右下, 左下] の 4 値)。

mod action;
mod state;
mod view;

#[cfg(test)]
mod tests;

pub use action::{ActionGroup, ActionGroupAction};
pub use state::ActionGroupState;
