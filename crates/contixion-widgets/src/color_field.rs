//! ColorField ウィジェット。

use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_layout::{AUTO, Axis, LayoutKind, LayoutNode, Paint};
use contixion_tokens::{Scale, Theme, TokenName, TokenValue, resolve};

use crate::common::resolve_color_or;

#[derive(Debug, Clone, PartialEq, Default)]
pub struct ColorFieldState {
    pub value: String,
    pub disabled: bool,
    pub focused: bool,
}

impl ColorFieldState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn height(&self, scale: Scale) -> f32 {
        match resolve(TokenName::ComponentHeight100, Theme::Light, scale) {
            Some(TokenValue::Length(v)) => v,
            _ => 32.0,
        }
    }

    pub fn corner_radius(&self, scale: Scale) -> f32 {
        match resolve(TokenName::CornerRadius100, Theme::Light, scale) {
            Some(TokenValue::Length(v)) => v,
            _ => 4.0,
        }
    }

    pub fn text_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        resolve_color_or(
            Some(TokenName::NeutralContentColorDefault),
            theme,
            scale,
            [0.15, 0.15, 0.15, 1.0],
        )
    }

    pub fn role(&self) -> Role {
        Role::TextInput
    }

    pub fn layout_node(&self, scale: Scale) -> LayoutNode {
        let h = self.height(scale);
        LayoutNode {
            kind: LayoutKind::Box as u32,
            axis: Axis::Row as u32,
            size: [AUTO, h],
            ..LayoutNode::default()
        }
    }

    pub fn paint(&self, theme: Theme, scale: Scale) -> Paint {
        Paint::solid(self.text_color(theme, scale))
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
                Effect::none()
            }
            ColorFieldAction::SetFocused(f) => {
                state.focused = f;
                Effect::none()
            }
            ColorFieldAction::SetDisabled(d) => {
                state.disabled = d;
                Effect::none()
            }
        }
    }
}
