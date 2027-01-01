//! contixion-input: input types and single-line text input, with no windowing dependency.

mod input;
mod text_input;

pub use input::{ImeEvent, Input, Key, Modifiers, PointerButton};
pub use text_input::{
    Composition, Preedit, TextInput, TextInputAction, TextInputState, action_for,
    boundary_at_or_before, goal_from_px, px_from_goal,
};
