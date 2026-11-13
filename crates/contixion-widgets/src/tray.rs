//! Tray ウィジェット (SWC 準拠)。

use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_layout::{AUTO, Axis, LayoutKind, LayoutNode, Paint};
use contixion_tokens::{Scale, Theme, TokenName};

use crate::common::{resolve_color_or, resolve_length_or};

#[derive(Debug, Clone, PartialEq)]
pub struct TrayState {
    pub open: bool,
}

impl Default for TrayState {
    fn default() -> Self {
        Self { open: true }
    }
}

impl TrayState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn top_to_content_area(&self, scale: Scale) -> f32 {
        resolve_length_or(
            Some(TokenName::TrayTopToContentArea),
            Theme::Light,
            scale,
            match scale {
                Scale::Desktop => 4.0,
                Scale::Mobile => 5.0,
            },
        )
    }

    pub fn content_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        resolve_color_or(
            Some(TokenName::NeutralContentColorDefault),
            theme,
            scale,
            [0.15, 0.15, 0.15, 1.0],
        )
    }

    pub fn role(&self) -> Role {
        Role::Dialog
    }

    pub fn layout_node(&self) -> LayoutNode {
        LayoutNode {
            kind: LayoutKind::Box as u32,
            axis: Axis::Column as u32,
            size: [AUTO, AUTO],
            ..LayoutNode::default()
        }
    }

    pub fn paint(&self, theme: Theme, scale: Scale) -> Paint {
        Paint::solid(self.content_color(theme, scale))
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum TrayAction {
    Close,
    Open,
}

#[derive(Debug, Default, Clone, Copy)]
pub struct Tray;

impl Reducer for Tray {
    type State = TrayState;
    type Action = TrayAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            TrayAction::Close => {
                state.open = false;
                Effect::none()
            }
            TrayAction::Open => {
                state.open = true;
                Effect::none()
            }
        }
    }
}
