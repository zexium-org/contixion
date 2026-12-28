//! `TagField` ウィジェット (SDD `tag-field` 準拠)。タグの並びと入力欄を 1 つの欄にまとめる。
//!
//! Enter (`Commit`) は入力を前後の空白で切ってタグへ足し、入力を空にする。空文字と重複は足さない。
//! 入力が空のときの Backspace (`DeleteBackward`) は、末尾のタグを削除できるときだけ取り除く。
//! `style` (`keyword`・`icon`・`thumbnail`・`avatar`) は `Tags` が描く項目に反映しない (`keyword` の描画のみ)。
//! 大きさと無効は `tags` と共有するため、`with_size` と `SetDisabled` でだけ変える。
//! 無効のとき `SetDisabled` 以外は無視する。
//!
//! 候補 (`suggestions`) は SDD の `combo-box` 合成に対応する。欄の役割は `combobox` で、`open` が
//! `aria-expanded` に対応する。入力 (`Input`) と `NavigateNext` は閉じていれば候補を開き、`Dismiss` は閉じる。
//! 候補の移動は端で止まる。候補を選ぶとタグへ足して入力を空にし、閉じる。
//!
//! 絞り込みは `Combobox` と同じくウィジェットが行う。ホストは候補の全件を渡し、入力を含むもの
//! (大文字・小文字は区別しない) のうち、既にタグになっているものを除いたものが並ぶ (`matches`)。
//! `focused_suggestion` と `SelectSuggestion` の添字は、並んでいる候補 (`matches`) の中の位置。

mod action;
mod state;
#[cfg(test)]
mod tests;
mod view;

pub use action::{TagField, TagFieldAction};
pub use state::TagFieldState;
