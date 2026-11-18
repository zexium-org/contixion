//! contixion-input: 入力型と 1 行テキスト入力。ウィンドウ系の依存を持たない。
//!
//! - `Input`: キー・テキスト・IME・ポインタ・フォーカス・サイズ変更の入力。
//! - `TextInput`: 1 行テキスト入力の Reducer (書記素単位の編集、IME のプリエディット)。

mod input;
mod text_input;

pub use input::{ImeEvent, Input, Key, Modifiers, PointerButton};
pub use text_input::{
    Composition, Preedit, TextInput, TextInputAction, TextInputState, action_for,
    boundary_at_or_before, goal_from_px, px_from_goal,
};
