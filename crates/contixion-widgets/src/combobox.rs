//! Combobox ウィジェット (SDD `combo-box` 準拠)。
//!
//! 値は `input` が保持する。`options.value` は使わない。`options.is_populated` は入力の空・非空と
//! 常に同期し、空のときは `placeholder` を薄い色で描く (SDD に `placeholder` option はないため状態が持つ)。
//!
//! 開閉は SDD の behavior に従う。入力 (`menu_trigger` が `manual` でないとき) と焦点
//! (`menu_trigger` が `focus` のとき) と上下移動で開き、`Dismiss` と選択と焦点喪失
//! (`SetFocused(false)`) で閉じる。
//! 候補 (`items`) は入力を含むものがメニューに並び、そのうち無効でないものだけが
//! 上下移動と選択の対象で、端では折り返さない。開いている間は候補のメニューを欄の下に組む
//! (`Picker`・`TagField` と同じ。浮かせる配置はホストの層が行う)。
//!
//! `is_read_only` は編集と開閉・選択を止め、焦点・hover・カーソル移動・`SetValue` は通す
//! (`DatePicker`・`DateField` と同じ規則)。

mod action;
mod state;
mod view;

#[cfg(test)]
mod tests;

pub use action::{Combobox, ComboboxAction};
pub use state::{ComboboxItem, ComboboxState};
