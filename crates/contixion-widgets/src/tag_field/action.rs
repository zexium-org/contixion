use contixion_core::{Effect, Reducer};
use contixion_input::{Key, TextInput, TextInputAction};

use super::state::TagFieldState;
use crate::tags::{TagItem, Tags, TagsAction};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TagFieldAction {
    Input(TextInputAction),
    Commit,
    DeleteBackward,
    Tags(TagsAction),
    SetPlaceholder(String),
    Dismiss,
    NavigateNext,
    /// SDD has no opening transition for this, so it does nothing while closed.
    NavigatePrevious,
    SelectSuggestion(usize),
    Key(Key),
    SetDisabled(bool),
    SetHovered(bool),
    SetFocused(bool),
}

#[derive(Debug, Default, Clone, Copy)]
pub struct TagField;

impl TagField {
    fn commit(state: &mut TagFieldState) {
        let label = state.input.text.trim().to_owned();
        if label.is_empty() || state.tags.items.iter().any(|tag| tag.label == label) {
            return;
        }
        state.tags.items.push(TagItem::new(label, true));
        state.input.text.clear();
        state.input.anchor = 0;
        state.input.cursor = 0;
        state.input.preedit = None;
        state.input.goal_x = None;
        state.open = false;
        state.focused_suggestion = None;
    }

    fn select_suggestion(state: &mut TagFieldState, index: usize) {
        let Some(label) = state
            .matches()
            .get(index)
            .map(|&suggestion| state.suggestions[suggestion].clone())
        else {
            return;
        };
        if !state.tags.items.iter().any(|tag| tag.label == label) {
            state.tags.items.push(TagItem::new(label, true));
        }
        state.input.text.clear();
        state.input.anchor = 0;
        state.input.cursor = 0;
        state.input.preedit = None;
        state.input.goal_x = None;
        state.open = false;
        state.focused_suggestion = None;
    }
}

contixion_widgets_core::impl_interactive!(TagFieldState, TagField, TagFieldAction {
    set_hovered => SetHovered,
    set_focused => SetFocused,
});

impl Reducer for TagField {
    type State = TagFieldState;
    type Action = TagFieldAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            TagFieldAction::SetDisabled(disabled) => {
                state.options.is_disabled = disabled;
                if disabled {
                    state.open = false;
                    state.focused_suggestion = None;
                }
                state.tags = std::mem::take(&mut state.tags).with_disabled(disabled);
            }
            _ if state.options.is_disabled => {}
            TagFieldAction::Input(action) => {
                state.open = true;
                if matches!(
                    action,
                    TextInputAction::Insert(_)
                        | TextInputAction::DeleteBackward
                        | TextInputAction::DeleteForward
                        | TextInputAction::Ime(_)
                ) {
                    state.focused_suggestion = None;
                }
                return TextInput
                    .reduce(&mut state.input, action)
                    .map(TagFieldAction::Input);
            }
            TagFieldAction::Dismiss => {
                state.open = false;
                state.focused_suggestion = None;
            }
            TagFieldAction::NavigateNext => {
                if state.open {
                    state.step_suggestion(true);
                } else {
                    state.open = true;
                }
            }
            TagFieldAction::NavigatePrevious => {
                if state.open {
                    state.step_suggestion(false);
                }
            }
            TagFieldAction::SelectSuggestion(index) => Self::select_suggestion(state, index),
            TagFieldAction::Key(key) => match key {
                Key::ArrowDown => {
                    return TagField.reduce(state, TagFieldAction::NavigateNext);
                }
                Key::ArrowUp => {
                    return TagField.reduce(state, TagFieldAction::NavigatePrevious);
                }
                Key::Escape => {
                    return TagField.reduce(state, TagFieldAction::Dismiss);
                }
                Key::Enter => match (state.open, state.focused_suggestion) {
                    (true, Some(index)) => Self::select_suggestion(state, index),
                    _ => Self::commit(state),
                },
                _ => {}
            },
            TagFieldAction::Commit => Self::commit(state),
            TagFieldAction::DeleteBackward if state.input.text.is_empty() => {
                if state.tags.items.last().is_some_and(|tag| tag.deletable) {
                    state.tags.items.pop();
                }
            }
            TagFieldAction::DeleteBackward => {
                state.focused_suggestion = None;
                return TextInput
                    .reduce(&mut state.input, TextInputAction::DeleteBackward)
                    .map(TagFieldAction::Input);
            }
            TagFieldAction::Tags(action) => {
                return Tags
                    .reduce(&mut state.tags, action)
                    .map(TagFieldAction::Tags);
            }
            TagFieldAction::SetPlaceholder(placeholder) => state.placeholder = placeholder,
            TagFieldAction::SetHovered(hovered) => state.hovered = hovered,
            TagFieldAction::SetFocused(focused) => state.focused = focused,
        }
        Effect::none()
    }
}
