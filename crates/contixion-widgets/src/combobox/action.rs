use contixion_core::{Effect, Reducer};
use contixion_design_data::components::ComboBoxMenuTrigger;
use contixion_input::{TextInput, TextInputAction, TextInputState};

use super::state::ComboboxState;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ComboboxAction {
    Input(TextInputAction),
    SetValue(String),
    ToggleOpen,
    Dismiss,
    NavigateNext,
    NavigatePrevious,
    Activate,
    Select(usize),
    SetHovered(bool),
    SetFocused(bool),
    SetDisabled(bool),
    SetReadOnly(bool),
}

#[derive(Debug, Default, Clone, Copy)]
pub struct Combobox;

contixion_widgets_core::impl_interactive!(ComboboxState, Combobox, ComboboxAction {
    set_hovered => SetHovered,
    set_focused => SetFocused,
});

impl Reducer for Combobox {
    type State = ComboboxState;
    type Action = ComboboxAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        if state.is_disabled && !matches!(action, ComboboxAction::SetDisabled(_)) {
            return Effect::none();
        }
        match action {
            ComboboxAction::Input(input_act) => {
                let edits = matches!(
                    input_act,
                    TextInputAction::Insert(_)
                        | TextInputAction::DeleteBackward
                        | TextInputAction::DeleteForward
                        | TextInputAction::Ime(_)
                );
                if state.is_read_only() && edits {
                    return Effect::none();
                }
                let effect = TextInput
                    .reduce(&mut state.input, input_act)
                    .map(ComboboxAction::Input);
                state.sync_populated();
                if edits {
                    state.highlighted = None;
                    if state.options.menu_trigger != ComboBoxMenuTrigger::Manual {
                        state.open = true;
                    }
                }
                return effect;
            }
            ComboboxAction::SetValue(val) => {
                state.input = TextInputState::with_text(val);
                state.sync_populated();
                state.highlighted = state.highlighted_for_value();
            }
            ComboboxAction::ToggleOpen if !state.is_read_only() => {
                if state.open {
                    state.close();
                } else {
                    state.open = true;
                    state.highlighted = state.highlighted_for_value();
                }
            }
            ComboboxAction::Dismiss => state.close(),
            ComboboxAction::NavigateNext if !state.is_read_only() => state.navigate(true),
            ComboboxAction::NavigatePrevious if !state.is_read_only() => state.navigate(false),
            ComboboxAction::Activate if !state.is_read_only() => {
                if state.open {
                    match state.highlighted {
                        Some(index) => state.select(index),
                        None => state.close(),
                    }
                }
            }
            ComboboxAction::Select(index) if !state.is_read_only() => state.select(index),
            ComboboxAction::ToggleOpen
            | ComboboxAction::NavigateNext
            | ComboboxAction::NavigatePrevious
            | ComboboxAction::Activate
            | ComboboxAction::Select(_) => {}
            ComboboxAction::SetHovered(h) => {
                state.hovered = h;
            }
            ComboboxAction::SetFocused(f) => {
                state.focused = f;
                if !f {
                    state.close();
                } else if !state.is_read_only()
                    && state.options.menu_trigger == ComboBoxMenuTrigger::Focus
                {
                    state.open = true;
                }
            }
            ComboboxAction::SetDisabled(d) => {
                state.options.is_disabled = d;
                if d {
                    state.close();
                }
            }
            ComboboxAction::SetReadOnly(read_only) => {
                state.options.is_read_only = read_only;
                if read_only {
                    state.close();
                }
            }
        }
        Effect::none()
    }
}
