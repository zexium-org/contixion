//! Picker ウィジェット (SDD 準拠)。

use std::ops::{Deref, DerefMut};

use crate::tokens::{Scale, Theme, TokenName};
use accesskit::Role;
use contixion_core::{Effect, Reducer};
pub use contixion_design_data::components::PickerOptions;

use crate::common::{Size, resolve_length_or};

#[derive(Debug, Clone, PartialEq, Default)]
pub struct PickerState {
    pub options: PickerOptions,
    pub open: bool,
    pub hovered: bool,
    pub focused: bool,
}

impl Deref for PickerState {
    type Target = PickerOptions;
    fn deref(&self) -> &Self::Target {
        &self.options
    }
}

impl DerefMut for PickerState {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.options
    }
}

impl PickerState {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn height(&self, scale: Scale) -> f32 {
        let size = Size::from(self.options.size);
        let tok = match size {
            Size::S => TokenName::ComponentHeight75,
            Size::M => TokenName::ComponentHeight100,
            Size::L => TokenName::ComponentHeight200,
            Size::XL => TokenName::ComponentHeight300,
        };
        resolve_length_or(
            Some(tok),
            Theme::Light,
            scale,
            match size {
                Size::S => 24.0,
                Size::M => 32.0,
                Size::L => 40.0,
                Size::XL => 48.0,
            },
        )
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::ComboBox
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PickerAction {
    Select(String),
    ToggleOpen,
    SetHovered(bool),
    SetFocused(bool),
    SetDisabled(bool),
}

#[derive(Debug, Default, Clone, Copy)]
pub struct Picker;

contixion_widgets_core::impl_interactive!(PickerState, Picker, PickerAction {
    set_hovered => SetHovered,
    set_focused => SetFocused,
});

impl Reducer for Picker {
    type State = PickerState;
    type Action = PickerAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        if state.is_disabled && !matches!(action, PickerAction::SetDisabled(_)) {
            return Effect::none();
        }
        match action {
            PickerAction::Select(val) => {
                state.options.value = Some(val);
                state.open = false;
            }
            PickerAction::ToggleOpen => {
                state.open = !state.open;
            }
            PickerAction::SetHovered(h) => {
                state.hovered = h;
            }
            PickerAction::SetFocused(f) => {
                state.focused = f;
            }
            PickerAction::SetDisabled(d) => {
                state.options.is_disabled = d;
            }
        }
        Effect::none()
    }
}

use crate::infield_button::InfieldButtonState;
use crate::view::{self, View};

impl PickerState {
    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let size = Size::from(self.options.size);
        let style = view::FieldStyle {
            size,
            height: self.height(scale),
            disabled: self.is_disabled,
            quiet: self.is_quiet,
            hovered: self.hovered,
            focused: self.focused || self.open,
            ..view::FieldStyle::default()
        };
        let value = self.value.as_deref().unwrap_or_default();
        view::field(theme, scale, &style)
            .with(
                view::field_text(
                    value,
                    self.placeholder.as_deref().unwrap_or("Select an option"),
                    size,
                    self.is_disabled,
                    theme,
                    scale,
                )
                .grow(1.0),
            )
            .with(
                InfieldButtonState::picker()
                    .with_size(size)
                    .with_disabled(self.is_disabled)
                    .field_view(theme, scale),
            )
    }
}
