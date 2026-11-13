//! ColorArea ウィジェット。

use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_layout::{Axis, LayoutKind, LayoutNode, Paint};
use contixion_tokens::{Scale, Theme, TokenName, TokenValue, resolve};

use crate::common::resolve_color_or;

#[derive(Debug, Clone, PartialEq)]
pub struct ColorAreaState {
    pub x: f32,
    pub y: f32,
    pub disabled: bool,
    pub focused: bool,
}

impl Default for ColorAreaState {
    fn default() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            disabled: false,
            focused: false,
        }
    }
}

impl ColorAreaState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn width(&self, scale: Scale) -> f32 {
        match resolve(TokenName::ColorAreaWidth, Theme::Light, scale) {
            Some(TokenValue::Length(v)) => v,
            _ => 192.0,
        }
    }

    pub fn height(&self, scale: Scale) -> f32 {
        match resolve(TokenName::ColorAreaHeight, Theme::Light, scale) {
            Some(TokenValue::Length(v)) => v,
            _ => 192.0,
        }
    }

    pub fn border_width(&self, scale: Scale) -> f32 {
        match resolve(TokenName::ColorAreaBorderWidth, Theme::Light, scale) {
            Some(TokenValue::Length(v)) => v,
            _ => 1.0,
        }
    }

    pub fn focus_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        resolve_color_or(
            Some(TokenName::FocusIndicatorColor),
            theme,
            scale,
            [0.29, 0.46, 1.0, 1.0],
        )
    }

    pub fn role(&self) -> Role {
        Role::Group
    }

    pub fn layout_node(&self, scale: Scale) -> LayoutNode {
        let w = self.width(scale);
        let h = self.height(scale);
        LayoutNode {
            kind: LayoutKind::Box as u32,
            axis: Axis::Row as u32,
            size: [w, h],
            ..LayoutNode::default()
        }
    }

    pub fn paint(&self, theme: Theme, scale: Scale) -> Paint {
        Paint::solid(self.focus_color(theme, scale))
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum ColorAreaAction {
    SetCoordinates(f32, f32),
    SetFocused(bool),
    SetDisabled(bool),
}

pub struct ColorArea;

impl Reducer for ColorArea {
    type State = ColorAreaState;
    type Action = ColorAreaAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            ColorAreaAction::SetCoordinates(x, y) => {
                if !state.disabled {
                    state.x = x.clamp(0.0, 1.0);
                    state.y = y.clamp(0.0, 1.0);
                }
                Effect::none()
            }
            ColorAreaAction::SetFocused(f) => {
                state.focused = f;
                Effect::none()
            }
            ColorAreaAction::SetDisabled(d) => {
                state.disabled = d;
                Effect::none()
            }
        }
    }
}
