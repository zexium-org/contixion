//! `ColorField` ウィジェット。

use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_tokens::{Scale, Theme, TokenName, TokenValue, resolve};

use crate::common::resolve_color_or;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ColorFieldState {
    pub value: String,
    pub disabled: bool,
    pub focused: bool,
}

impl ColorFieldState {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn height(&self, scale: Scale) -> f32 {
        match resolve(TokenName::ComponentHeight100, Theme::Light, scale) {
            Some(TokenValue::Length(v)) => v,
            _ => 32.0,
        }
    }

    #[must_use]
    pub fn corner_radius(&self, scale: Scale) -> f32 {
        match resolve(TokenName::CornerRadius100, Theme::Light, scale) {
            Some(TokenValue::Length(v)) => v,
            _ => 4.0,
        }
    }

    #[must_use]
    pub fn text_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        resolve_color_or(
            Some(TokenName::NeutralContentColorDefault),
            theme,
            scale,
            [0.15, 0.15, 0.15, 1.0],
        )
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::TextInput
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ColorFieldAction {
    SetColor(String),
    SetFocused(bool),
    SetDisabled(bool),
}

pub struct ColorField;

impl Reducer for ColorField {
    type State = ColorFieldState;
    type Action = ColorFieldAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            ColorFieldAction::SetColor(c) => {
                if !state.disabled {
                    state.value = c;
                }
            }
            ColorFieldAction::SetFocused(f) => {
                state.focused = f;
            }
            ColorFieldAction::SetDisabled(d) => {
                state.disabled = d;
            }
        }
        Effect::none()
    }
}

use crate::view::{self, View};

fn parse_hex(value: &str) -> Option<[f32; 4]> {
    let hex = value.strip_prefix('#')?;
    if hex.len() != 6 {
        return None;
    }
    let channel = |i: usize| {
        u8::from_str_radix(&hex[i..i + 2], 16)
            .ok()
            .map(|c| f32::from(c) / 255.0)
    };
    Some([channel(0)?, channel(2)?, channel(4)?, 1.0])
}

impl ColorFieldState {
    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let h = self.height(scale);
        let style = view::FieldStyle {
            height: h,
            disabled: self.disabled,
            focused: self.focused,
            ..view::FieldStyle::default()
        };
        let mut v = view::field(theme, scale, &style);
        if let Some(color) = parse_hex(&self.value) {
            v = v.with(view::disc(h * 0.5, color));
        }
        v.with(view::field_text(
            &self.value,
            "",
            crate::common::Size::M,
            self.disabled,
            theme,
            scale,
        ))
    }
}
