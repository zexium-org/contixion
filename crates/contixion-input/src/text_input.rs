//! Text input state, actions and reducer, including IME preedit.
//!
//! Positions are UTF-8 byte offsets; movement and deletion are by grapheme cluster.
//! The host wraps lines with `LineMap` and sends `SetCursor` / `MoveVertical`.

use std::ops::Range;

use contixion_core::{Effect, Reducer};
use unicode_segmentation::UnicodeSegmentation;

use crate::input::{ImeEvent, Input, Key};

mod action;
mod state;
pub use action::{TextInput, action_for, boundary_at_or_before};
use action::{next_boundary, previous_boundary};
pub use state::{
    Composition, Preedit, TextInputAction, TextInputState, goal_from_px, px_from_goal,
};

#[cfg(test)]
mod test_helpers {
    use super::*;

    pub(super) fn run(actions: impl IntoIterator<Item = TextInputAction>) -> TextInputState {
        let mut state = TextInputState::default();
        for action in actions {
            TextInput.reduce(&mut state, action);
        }
        state
    }

    pub(super) fn insert(s: &str) -> TextInputAction {
        TextInputAction::Insert(s.into())
    }

    pub(super) fn preedit(text: &str, cursor: Option<(usize, usize)>) -> TextInputAction {
        TextInputAction::Ime(ImeEvent::Preedit {
            text: text.into(),
            cursor,
        })
    }

    pub(super) fn commit(text: &str) -> TextInputAction {
        TextInputAction::Ime(ImeEvent::Commit(text.into()))
    }

    pub(super) fn caret(state: &TextInputState) -> (usize, usize) {
        (state.anchor, state.cursor)
    }

    pub(super) fn vertical(index: usize, extend: bool, goal_x: u32) -> TextInputAction {
        TextInputAction::MoveVertical {
            index,
            extend,
            goal_x,
        }
    }

    pub(super) fn at(index: usize, extend: bool) -> TextInputAction {
        TextInputAction::SetCursor { index, extend }
    }
}
#[cfg(test)]
use test_helpers::*;

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_more;
