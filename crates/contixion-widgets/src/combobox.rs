//! Combobox ウィジェット (SWC 準拠)。

use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_input::{TextInput, TextInputAction, TextInputState};
use contixion_tokens::{Scale, Theme, TokenName};

use crate::common::{Size, resolve_length_or};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ComboboxState {
    pub input: TextInputState,
    pub size: Size,
    pub open: bool,
    pub disabled: bool,
    pub quiet: bool,
    pub hovered: bool,
    pub focused: bool,
}

impl Default for ComboboxState {
    fn default() -> Self {
        Self {
            input: TextInputState::default(),
            size: Size::M,
            open: false,
            disabled: false,
            quiet: false,
            hovered: false,
            focused: false,
        }
    }
}

impl ComboboxState {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn height(&self, scale: Scale) -> f32 {
        let tok = match self.size {
            Size::S => TokenName::ComponentHeight75,
            Size::M => TokenName::ComponentHeight100,
            Size::L => TokenName::ComponentHeight200,
            Size::XL => TokenName::ComponentHeight300,
        };
        resolve_length_or(
            Some(tok),
            Theme::Light,
            scale,
            match self.size {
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
    Hover(bool),
    Focus(bool),
    SetDisabled(bool),
}

#[derive(Debug, Default, Clone, Copy)]
pub struct Combobox;

impl Reducer for Combobox {
    type State = ComboboxState;
    type Action = ComboboxAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        if state.disabled && !matches!(action, ComboboxAction::SetDisabled(_)) {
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
            ComboboxAction::Hover(h) => {
                state.hovered = h;
            }
            ComboboxAction::Focus(f) => {
                state.focused = f;
            }
            ComboboxAction::SetDisabled(d) => {
                state.disabled = d;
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
        let style = view::FieldStyle {
            size: self.size,
            height: self.height(scale),
            disabled: self.disabled,
            quiet: self.quiet,
            hovered: self.hovered,
            focused: self.focused || self.open,
            ..view::FieldStyle::default()
        };
        view::field(theme, scale, &style)
            .with(view::text_edit(
                &self.input,
                "",
                self.size,
                self.disabled,
                self.focused,
                theme,
                scale,
            ))
            .with(
                InfieldButtonState::picker()
                    .with_size(self.size)
                    .with_disabled(self.disabled)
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
