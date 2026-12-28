//! `ScrollView` ウィジェット。固定の大きさの窓 (`Clip`) の中で内容を動かす。
//!
//! 単位は論理 px。`offset` は内容の原点から窓の左上までの距離で、内容は窓の中で `-offset` だけ動く。
//!
//! スムーズスクロール: `Wheel` / `Step` / `Page` は `target_offset` へ積み、`tick(dt)` が時定数 80ms の指数減衰で `offset` を寄せる。ドラッグ・`ScrollTo`・`ScrollIntoView`・reduced-motion は即時。
//!
//! 不変条件: 有効な軸 a で `0 ≤ offset[a] ≤ max(content[a] − viewport[a], 0)` (`target_offset` も同じ)。無効な軸で `offset[a] = 0`。
//! 状態を変える Reducer の全ての分岐の後に `ScrollViewState::settle` が `offset` を範囲へ収める。
//! 範囲は `max(…, 0)` により非負かつ非数でないため、`clamp` は panic せず、不変条件は全ての Action の後で成立する。
//!
//! 測定: `content` と `viewport` はホストがレイアウト後に `ScrollViewAction::measured` で求めて送る。
//! `content` は内容ノードの自然寸法であり、`offset` に依存しない。`offset` が変わった場合の再レイアウトは 1 回で足りる。

mod action;
mod state;
#[cfg(test)]
mod tests;

pub use action::{ScrollView, ScrollViewAction};
pub use state::{ScrollAxes, ScrollDir, ScrollPart, ScrollViewState};
