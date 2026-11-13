//! Tooltip ウィジェット (SWC 準拠)。

use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_layout::{AUTO, Axis, LayoutKind, LayoutNode, Paint};
use contixion_tokens::{Scale, Theme, TokenName};

use crate::common::{resolve_color_or, resolve_length_or};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum TooltipPlacement {
    #[default]
    Top,
    Bottom,
    Left,
    Right,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TooltipState {
    pub label: String,
    pub open: bool,
    pub placement: TooltipPlacement,
}

impl Default for TooltipState {
    fn default() -> Self {
        Self {
            label: String::new(),
            open: false,
            placement: TooltipPlacement::Top,
        }
    }
}

impl TooltipState {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            ..Self::default()
        }
    }

    pub fn max_width(&self, scale: Scale) -> f32 {
        resolve_length_or(
            Some(TokenName::TooltipMaximumWidth),
            Theme::Light,
            scale,
            match scale {
                Scale::Desktop => 160.0,
                Scale::Mobile => 200.0,
            },
        )
    }

    pub fn tip_height(&self, scale: Scale) -> f32 {
        resolve_length_or(
            Some(TokenName::TooltipTipHeight),
            Theme::Light,
            scale,
            match scale {
                Scale::Desktop => 5.0,
                Scale::Mobile => 6.0,
            },
        )
    }

    pub fn tip_width(&self, scale: Scale) -> f32 {
        resolve_length_or(
            Some(TokenName::TooltipTipWidth),
            Theme::Light,
            scale,
            match scale {
                Scale::Desktop => 10.0,
                Scale::Mobile => 12.0,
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
        Role::Tooltip
    }

    pub fn layout_node(&self, scale: Scale) -> LayoutNode {
        let max_w = self.max_width(scale);

        LayoutNode {
            kind: LayoutKind::Box as u32,
            axis: Axis::Row as u32,
            max: [max_w, AUTO],
            size: [AUTO, AUTO],
            ..LayoutNode::default()
        }
    }

    pub fn paint(&self, theme: Theme, scale: Scale) -> Paint {
        Paint::solid(self.content_color(theme, scale))
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum TooltipAction {
    Open,
    Close,
    Toggle,
    SetLabel(String),
}

#[derive(Debug, Default, Clone, Copy)]
pub struct Tooltip;

impl Reducer for Tooltip {
    type State = TooltipState;
    type Action = TooltipAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            TooltipAction::Open => {
                state.open = true;
                Effect::none()
            }
            TooltipAction::Close => {
                state.open = false;
                Effect::none()
            }
            TooltipAction::Toggle => {
                state.open = !state.open;
                Effect::none()
            }
            TooltipAction::SetLabel(lbl) => {
                state.label = lbl;
                Effect::none()
            }
        }
    }
}
