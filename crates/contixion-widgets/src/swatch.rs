//! Swatch ウィジェット。

use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_layout::{Axis, LayoutKind, LayoutNode, Paint};
use contixion_tokens::{Scale, Theme, TokenName, TokenValue, resolve};

use crate::Size;
use crate::common::resolve_color_or;

#[derive(Debug, Clone, PartialEq)]
pub struct SwatchState {
    pub color: [f32; 4],
    pub selected: bool,
    pub disabled: bool,
    pub size: Size,
}

impl Default for SwatchState {
    fn default() -> Self {
        Self {
            color: [1.0, 1.0, 1.0, 1.0],
            selected: false,
            disabled: false,
            size: Size::M,
        }
    }
}

impl SwatchState {
    pub fn new(color: [f32; 4]) -> Self {
        Self {
            color,
            ..Self::default()
        }
    }

    pub fn size_dimension(&self, scale: Scale) -> f32 {
        let tok = match self.size {
            Size::S => TokenName::SwatchSizeSmall,
            Size::M => TokenName::SwatchSizeMedium,
            Size::L | Size::XL => TokenName::SwatchSizeLarge,
        };
        match resolve(tok, Theme::Light, scale) {
            Some(TokenValue::Length(v)) => v,
            _ => 32.0,
        }
    }

    pub fn border_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        resolve_color_or(
            Some(TokenName::SwatchBorderColor),
            theme,
            scale,
            [0.0, 0.0, 0.0, 1.0],
        )
    }

    pub fn role(&self) -> Role {
        Role::Button
    }

    pub fn layout_node(&self, scale: Scale) -> LayoutNode {
        let s = self.size_dimension(scale);
        LayoutNode {
            kind: LayoutKind::Box as u32,
            axis: Axis::Row as u32,
            size: [s, s],
            ..LayoutNode::default()
        }
    }

    pub fn paint(&self, theme: Theme, scale: Scale) -> Paint {
        Paint::solid(self.border_color(theme, scale))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SwatchAction {
    ToggleSelected,
    SetSelected(bool),
    SetDisabled(bool),
}

pub struct Swatch;

impl Reducer for Swatch {
    type State = SwatchState;
    type Action = SwatchAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            SwatchAction::ToggleSelected => {
                if !state.disabled {
                    state.selected = !state.selected;
                }
                Effect::none()
            }
            SwatchAction::SetSelected(s) => {
                if !state.disabled {
                    state.selected = s;
                }
                Effect::none()
            }
            SwatchAction::SetDisabled(d) => {
                state.disabled = d;
                Effect::none()
            }
        }
    }
}
