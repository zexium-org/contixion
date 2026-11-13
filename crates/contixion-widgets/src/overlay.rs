//! Overlay ウィジェット (SWC 準拠)。

use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_layout::{AUTO, Axis, LayoutKind, LayoutNode, Paint};
use contixion_tokens::{Scale, Theme, TokenName};

use crate::common::resolve_color_or;

#[derive(Debug, Clone, PartialEq)]
pub struct OverlayState {
    pub open: bool,
    pub modal: bool,
    pub receive_focus: bool,
}

impl Default for OverlayState {
    fn default() -> Self {
        Self {
            open: false,
            modal: false,
            receive_focus: true,
        }
    }
}

impl OverlayState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn background_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        resolve_color_or(
            Some(TokenName::OverlayColor),
            theme,
            scale,
            [0.0, 0.0, 0.0, 0.4],
        )
    }

    pub fn role(&self) -> Role {
        Role::Window
    }

    pub fn layout_node(&self) -> LayoutNode {
        LayoutNode {
            kind: LayoutKind::Box as u32,
            axis: Axis::Row as u32,
            size: [AUTO, AUTO],
            ..LayoutNode::default()
        }
    }

    pub fn paint(&self, theme: Theme, scale: Scale) -> Paint {
        Paint::solid(self.background_color(theme, scale))
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum OverlayAction {
    Open,
    Close,
    Toggle,
}

#[derive(Debug, Default, Clone, Copy)]
pub struct Overlay;

impl Reducer for Overlay {
    type State = OverlayState;
    type Action = OverlayAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            OverlayAction::Open => {
                state.open = true;
                Effect::none()
            }
            OverlayAction::Close => {
                state.open = false;
                Effect::none()
            }
            OverlayAction::Toggle => {
                state.open = !state.open;
                Effect::none()
            }
        }
    }
}
