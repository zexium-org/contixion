//! Combobox ウィジェット (SDD `combo-box` 準拠)。
//!
//! 値は `input` が保持する。`options.value` は使わない。

use std::ops::{Deref, DerefMut};

use crate::tokens::{Scale, Theme, TokenName};
use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_design_data::components::ComboBoxOptions;
use contixion_input::{TextInput, TextInputAction, TextInputState};

use crate::common::{Size, resolve_length_or};

#[derive(Debug, Clone, PartialEq, Default)]
pub struct ComboboxState {
    pub options: ComboBoxOptions,
    pub input: TextInputState,
    pub open: bool,
    pub quiet: bool,
    pub hovered: bool,
    pub focused: bool,
}

impl Deref for ComboboxState {
    type Target = ComboBoxOptions;
    fn deref(&self) -> &Self::Target {
        &self.options
    }
}

impl DerefMut for ComboboxState {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.options
    }
}

impl ComboboxState {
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
    pub fn with_value(value: impl Into<String>) -> Self {
        Self {
            input: TextInputState::with_text(value),
            ..Self::default()
        }
    }

    #[must_use]
    pub fn value(&self) -> &str {
        &self.input.text
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::ComboBox
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ComboboxAction {
    Input(TextInputAction),
    SetValue(String),
    ToggleOpen,
    SetHovered(bool),
    SetFocused(bool),
    SetDisabled(bool),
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
                return TextInput
                    .reduce(&mut state.input, input_act)
                    .map(ComboboxAction::Input);
            }
            ComboboxAction::SetValue(val) => {
                state.input = TextInputState::with_text(val);
            }
            ComboboxAction::ToggleOpen => {
                state.open = !state.open;
            }
            ComboboxAction::SetHovered(h) => {
                state.hovered = h;
            }
            ComboboxAction::SetFocused(f) => {
                state.focused = f;
            }
            ComboboxAction::SetDisabled(d) => {
                state.options.is_disabled = d;
            }
        }
        Effect::none()
    }
}

use crate::infield_button::InfieldButtonState;
use crate::view::{self, View};

impl ComboboxState {
    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let size = Size::from(self.options.size);
        let style = view::FieldStyle {
            size,
            height: self.height(scale),
            disabled: self.is_disabled,
            quiet: self.quiet,
            hovered: self.hovered,
            focused: self.focused || self.open,
            ..view::FieldStyle::default()
        };
        view::field(theme, scale, &style)
            .with(view::text_edit(
                &self.input,
                "",
                size,
                self.is_disabled,
                self.focused,
                theme,
                scale,
            ))
            .with(
                InfieldButtonState::picker()
                    .with_size(size)
                    .with_disabled(self.is_disabled)
                    .field_view(theme, scale),
            )
    }

    /// 欄の根から本文までの前順距離。
    #[must_use]
    pub const fn text_node() -> usize {
        1
    }

    /// 欄の根からキャレットまでの前順距離。
    #[must_use]
    pub fn caret_node(&self) -> Option<usize> {
        view::caret_offset(&self.input).map(|offset| Self::text_node() + offset)
    }
}
