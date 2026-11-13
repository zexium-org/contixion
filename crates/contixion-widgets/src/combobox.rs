//! Combobox ウィジェット (SWC 準拠)。

use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_tokens::{Scale, Theme, TokenName};

use crate::common::{Size, resolve_color_or, resolve_length_or};

#[derive(Debug, Clone, PartialEq)]
pub struct ComboboxState {
    pub value: String,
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
            value: String::new(),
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
    pub fn new() -> Self {
        Self::default()
    }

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

    pub fn text_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        if self.disabled {
            resolve_color_or(
                Some(TokenName::DisabledContentColor),
                theme,
                scale,
                [0.55, 0.55, 0.55, 1.0],
            )
        } else {
            resolve_color_or(
                Some(TokenName::NeutralContentColorDefault),
                theme,
                scale,
                [0.15, 0.15, 0.15, 1.0],
            )
        }
    }

    pub fn role(&self) -> Role {
        Role::ComboBox
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum ComboboxAction {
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
            ComboboxAction::SetValue(val) => {
                state.value = val;
                Effect::none()
            }
            ComboboxAction::ToggleOpen => {
                state.open = !state.open;
                Effect::none()
            }
            ComboboxAction::Hover(h) => {
                state.hovered = h;
                Effect::none()
            }
            ComboboxAction::Focus(f) => {
                state.focused = f;
                Effect::none()
            }
            ComboboxAction::SetDisabled(d) => {
                state.disabled = d;
                Effect::none()
            }
        }
    }
}

use crate::view::{self, View};

impl ComboboxState {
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
            .with(
                view::field_text(&self.value, "", self.size, self.disabled, theme, scale).grow(1.0),
            )
            .with(view::triangle(
                view::Direction::Down,
                view::font(self.size, scale) * 0.7,
                self.text_color(theme, scale),
            ))
    }
}
