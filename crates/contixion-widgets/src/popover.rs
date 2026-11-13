//! Popover ウィジェット (SWC 準拠)。

use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_layout::{AUTO, Axis, LayoutKind, LayoutNode, Paint};
use contixion_tokens::{Scale, Theme, TokenName};

use crate::common::{resolve_color_or, resolve_length_or};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum PopoverPlacement {
    #[default]
    Bottom,
    Top,
    Left,
    Right,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PopoverState {
    pub open: bool,
    pub tip: bool,
    pub placement: PopoverPlacement,
}

impl Default for PopoverState {
    fn default() -> Self {
        Self {
            open: false,
            tip: false,
            placement: PopoverPlacement::Bottom,
        }
    }
}

impl PopoverState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn tip_height(&self, scale: Scale) -> f32 {
        resolve_length_or(Some(TokenName::PopoverTipHeight), Theme::Light, scale, 8.0)
    }

    pub fn tip_width(&self, scale: Scale) -> f32 {
        resolve_length_or(Some(TokenName::PopoverTipWidth), Theme::Light, scale, 16.0)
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
        Role::Group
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
        Paint::solid(self.content_color(theme, scale))
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum PopoverAction {
    Open,
    Close,
    Toggle,
    SetPlacement(PopoverPlacement),
}

#[derive(Debug, Default, Clone, Copy)]
pub struct Popover;

impl Reducer for Popover {
    type State = PopoverState;
    type Action = PopoverAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            PopoverAction::Open => {
                state.open = true;
                Effect::none()
            }
            PopoverAction::Close => {
                state.open = false;
                Effect::none()
            }
            PopoverAction::Toggle => {
                state.open = !state.open;
                Effect::none()
            }
            PopoverAction::SetPlacement(p) => {
                state.placement = p;
                Effect::none()
            }
        }
    }
}
