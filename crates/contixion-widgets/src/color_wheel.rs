//! ColorWheel ウィジェット。

use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_layout::{Axis, LayoutKind, LayoutNode, Paint};
use contixion_tokens::{Scale, Theme, TokenName, TokenValue, resolve};

use crate::common::resolve_color_or;

#[derive(Debug, Clone, PartialEq)]
pub struct ColorWheelState {
    pub hue: f32,
    pub disabled: bool,
    pub focused: bool,
}

impl Default for ColorWheelState {
    fn default() -> Self {
        Self {
            hue: 0.0,
            disabled: false,
            focused: false,
        }
    }
}

impl ColorWheelState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn width(&self, scale: Scale) -> f32 {
        match resolve(TokenName::ColorWheelWidth, Theme::Light, scale) {
            Some(TokenValue::Length(v)) => v,
            _ => 192.0,
        }
    }

    pub fn area_margin(&self, scale: Scale) -> f32 {
        match resolve(TokenName::ColorWheelColorAreaMargin, Theme::Light, scale) {
            Some(TokenValue::Length(v)) => v,
            _ => 12.0,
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
        Role::Slider
    }

    pub fn layout_node(&self, scale: Scale) -> LayoutNode {
        let w = self.width(scale);
        LayoutNode {
            kind: LayoutKind::Box as u32,
            axis: Axis::Row as u32,
            size: [w, w],
            ..LayoutNode::default()
        }
    }

    pub fn paint(&self, theme: Theme, scale: Scale) -> Paint {
        Paint::solid(self.focus_color(theme, scale))
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum ColorWheelAction {
    SetHue(f32),
    SetFocused(bool),
    SetDisabled(bool),
}

pub struct ColorWheel;

impl Reducer for ColorWheel {
    type State = ColorWheelState;
    type Action = ColorWheelAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            ColorWheelAction::SetHue(h) => {
                if !state.disabled {
                    state.hue = h.rem_euclid(360.0);
                }
                Effect::none()
            }
            ColorWheelAction::SetFocused(f) => {
                state.focused = f;
                Effect::none()
            }
            ColorWheelAction::SetDisabled(d) => {
                state.disabled = d;
                Effect::none()
            }
        }
    }
}
