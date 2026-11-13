//! ColorSlider ウィジェット。

use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_layout::{AUTO, Axis, LayoutKind, LayoutNode, Paint};
use contixion_tokens::{Scale, Theme, TokenName, TokenValue, resolve};

use crate::common::resolve_color_or;

#[derive(Debug, Clone, PartialEq)]
pub struct ColorSliderState {
    pub value: f32,
    pub vertical: bool,
    pub disabled: bool,
    pub focused: bool,
}

impl Default for ColorSliderState {
    fn default() -> Self {
        Self {
            value: 0.0,
            vertical: false,
            disabled: false,
            focused: false,
        }
    }
}

impl ColorSliderState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn track_width(&self, scale: Scale) -> f32 {
        match resolve(TokenName::ColorControlTrackWidth, Theme::Light, scale) {
            Some(TokenValue::Length(v)) => v,
            _ => 24.0,
        }
    }

    pub fn border_width(&self, scale: Scale) -> f32 {
        match resolve(TokenName::ColorSliderBorderWidth, Theme::Light, scale) {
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
        Role::Slider
    }

    pub fn layout_node(&self, scale: Scale) -> LayoutNode {
        let tw = self.track_width(scale);
        LayoutNode {
            kind: LayoutKind::Box as u32,
            axis: if self.vertical {
                Axis::Column as u32
            } else {
                Axis::Row as u32
            },
            size: if self.vertical {
                [tw, AUTO]
            } else {
                [AUTO, tw]
            },
            ..LayoutNode::default()
        }
    }

    pub fn paint(&self, theme: Theme, scale: Scale) -> Paint {
        Paint::solid(self.focus_color(theme, scale))
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum ColorSliderAction {
    SetValue(f32),
    SetFocused(bool),
    SetDisabled(bool),
}

pub struct ColorSlider;

impl Reducer for ColorSlider {
    type State = ColorSliderState;
    type Action = ColorSliderAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            ColorSliderAction::SetValue(v) => {
                if !state.disabled {
                    state.value = v.clamp(0.0, 1.0);
                }
                Effect::none()
            }
            ColorSliderAction::SetFocused(f) => {
                state.focused = f;
                Effect::none()
            }
            ColorSliderAction::SetDisabled(d) => {
                state.disabled = d;
                Effect::none()
            }
        }
    }
}
