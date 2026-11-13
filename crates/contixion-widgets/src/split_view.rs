//! SplitView ウィジェット。

use crate::common::resolve_color_or;
use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_layout::{AUTO, Axis, LayoutKind, LayoutNode, Paint};
use contixion_tokens::{Scale, Theme, TokenName, TokenValue, resolve};

#[derive(Debug, Clone, PartialEq)]
pub struct SplitViewState {
    pub position: f32,
    pub horizontal: bool,
    pub resizable: bool,
    pub focused: bool,
}

impl Default for SplitViewState {
    fn default() -> Self {
        Self {
            position: 0.5,
            horizontal: true,
            resizable: true,
            focused: false,
        }
    }
}

impl SplitViewState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn border_width_200(&self, scale: Scale) -> f32 {
        match resolve(TokenName::BorderWidth200, Theme::Light, scale) {
            Some(TokenValue::Length(v)) => v,
            _ => 2.0,
        }
    }

    pub fn border_width_400(&self, scale: Scale) -> f32 {
        match resolve(TokenName::BorderWidth400, Theme::Light, scale) {
            Some(TokenValue::Length(v)) => v,
            _ => 4.0,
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
        Role::Splitter
    }

    pub fn layout_node(&self) -> LayoutNode {
        LayoutNode {
            kind: LayoutKind::Box as u32,
            axis: if self.horizontal {
                Axis::Row as u32
            } else {
                Axis::Column as u32
            },
            size: [AUTO, AUTO],
            ..LayoutNode::default()
        }
    }

    pub fn paint(&self, theme: Theme, scale: Scale) -> Paint {
        Paint::solid(self.focus_color(theme, scale))
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum SplitViewAction {
    SetPosition(f32),
    SetFocused(bool),
}

pub struct SplitView;

impl Reducer for SplitView {
    type State = SplitViewState;
    type Action = SplitViewAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            SplitViewAction::SetPosition(pos) => {
                if state.resizable {
                    state.position = pos.clamp(0.0, 1.0);
                }
                Effect::none()
            }
            SplitViewAction::SetFocused(f) => {
                state.focused = f;
                Effect::none()
            }
        }
    }
}
