//! `Calendar` ウィジェット (SDD `calendar` 準拠)。1〜3 か月を並べ、日または区間を選ぶ。
//!
//! `single-calendar`・`double-calendar`・`triple-calendar` は `visible_months` が 1・2・3 の `calendar` と同じ部品である
//! (SDD は 3 つを固定の旧名として残し、`calendar` の option `visibleMonths` へ統合した)。`CalendarState::single`・`double`・`triple` が対応する。
//!
//! 選択値は `CalendarValue` が唯一の保持先。`selection_mode` が `single` なら `Day`、`range` なら 1 回目の選択が `Anchor`、
//! 2 回目が `Range` (前後は入れ替える)。`Anchor` の間は、ホバー中の日までを区間として仮描画する。
//! `Previous`・`Next` は 1 か月ずつ動かす。`min_value`・`max_value` (`YYYY-MM-DD`) の外にある月へは動かない。
//! 無効 (`is_disabled`)、`min_value`・`max_value` の外、`unavailable` の日は選べない。`unavailable` の日は取り消し線で描く。
//! 今日 (`today`) は暦の依存を避けるためホストが渡す。
//! ヒット判定は `View` の `target` の `tag` を `CalendarHit::from_tag` へ渡す。月の見出し・題・補助文の
//! `target` は SDD の part (`CalendarPart`) の値で、ヒット判定の `tag` とは範囲を分ける。
//! 前後の月へのボタンは `in-field-button` (灰色の塗りと山形) で描く。`description` があれば
//! 先頭の月の下へ補助文を描き、`is_error` のときは否定色にする。

mod action;
mod state;
mod types;
mod view;

#[cfg(test)]
mod tests;

pub use action::{Calendar, CalendarAction};
pub use state::CalendarState;
pub use types::{CalendarHit, CalendarLabels, CalendarValue};
