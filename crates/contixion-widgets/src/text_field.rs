//! `TextField` ウィジェット (SWC 準拠)。

use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_input::{TextInput, TextInputAction, TextInputState};
use contixion_tokens::{Scale, Theme, TokenName};

use crate::common::{Size, resolve_length_or};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextFieldState {
    pub input: TextInputState,
    pub placeholder: String,
    pub size: Size,
    pub multiline: bool,
    pub disabled: bool,
    pub readonly: bool,
    pub invalid: bool,
    pub quiet: bool,
    pub hovered: bool,
    pub focused: bool,
}

impl Default for TextFieldState {
    fn default() -> Self {
        Self {
            input: TextInputState::default(),
            placeholder: String::new(),
            size: Size::M,
            multiline: false,
            disabled: false,
            readonly: false,
            invalid: false,
            quiet: false,
            hovered: false,
            focused: false,
        }
    }
}

impl TextFieldState {
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            input: TextInputState::with_text(text),
            ..Self::default()
        }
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
    pub const fn role(&self) -> Role {
        if self.multiline {
            Role::MultilineTextInput
        } else {
            Role::TextInput
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TextFieldAction {
    Input(TextInputAction),
    SetText(String),
    SetPlaceholder(String),
    SetMultiline(bool),
    SetDisabled(bool),
    SetReadonly(bool),
    SetInvalid(bool),
    SetQuiet(bool),
    Hover(bool),
    Focus(bool),
}

#[derive(Debug, Default, Clone, Copy)]
pub struct TextField;

impl Reducer for TextField {
    type State = TextFieldState;
    type Action = TextFieldAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        if state.disabled && !matches!(action, TextFieldAction::SetDisabled(_)) {
            return Effect::none();
        }
        match action {
            TextFieldAction::Input(input_act) => {
                if state.readonly {
                    Effect::none()
                } else {
                    let eff = TextInput.reduce(&mut state.input, input_act);
                    eff.map(TextFieldAction::Input)
                }
            }
            TextFieldAction::SetText(text) => {
                let len = text.len();
                state.input.text = text;
                state.input.anchor = len;
                state.input.cursor = len;
                state.input.preedit = None;
                Effect::none()
            }
            TextFieldAction::SetPlaceholder(p) => {
                state.placeholder = p;
                Effect::none()
            }
            TextFieldAction::SetMultiline(m) => {
                state.multiline = m;
                Effect::none()
            }
            TextFieldAction::SetDisabled(d) => {
                state.disabled = d;
                Effect::none()
            }
            TextFieldAction::SetReadonly(r) => {
                state.readonly = r;
                Effect::none()
            }
            TextFieldAction::SetInvalid(i) => {
                state.invalid = i;
                Effect::none()
            }
            TextFieldAction::SetQuiet(q) => {
                state.quiet = q;
                Effect::none()
            }
            TextFieldAction::Hover(h) => {
                state.hovered = h;
                Effect::none()
            }
            TextFieldAction::Focus(f) => {
                state.focused = f;
                Effect::none()
            }
        }
    }
}

use crate::view::{self, View};

impl TextFieldState {
    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let style = view::FieldStyle {
            size: self.size,
            height: self.height(scale),
            disabled: self.disabled,
            invalid: self.invalid,
            quiet: self.quiet,
            hovered: self.hovered,
            focused: self.focused,
            pill: false,
        };
        view::field(theme, scale, &style).with(view::text_edit(
            &self.input,
            &self.placeholder,
            self.size,
            self.disabled,
            self.focused,
            theme,
            scale,
        ))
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
