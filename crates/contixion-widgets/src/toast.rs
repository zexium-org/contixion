//! Toast ウィジェット (SWC 準拠)。

use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_layout::{AUTO, Axis, LayoutKind, LayoutNode, Paint};
use contixion_tokens::{Scale, Theme, TokenName};

use crate::common::{resolve_color_or, resolve_length_or};

#[derive(Debug, Clone, PartialEq)]
pub struct ToastState {
    pub message: String,
    pub open: bool,
    pub timeout: Option<u64>,
}

impl Default for ToastState {
    fn default() -> Self {
        Self {
            message: String::new(),
            open: true,
            timeout: Some(6000),
        }
    }
}

impl ToastState {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            ..Self::default()
        }
    }

    pub fn height(&self, scale: Scale) -> f32 {
        resolve_length_or(
            Some(TokenName::ToastHeight),
            Theme::Light,
            scale,
            match scale {
                Scale::Desktop => 52.0,
                Scale::Mobile => 60.0,
            },
        )
    }

    pub fn max_width(&self, scale: Scale) -> f32 {
        resolve_length_or(
            Some(TokenName::ToastMaximumWidth),
            Theme::Light,
            scale,
            match scale {
                Scale::Desktop => 336.0,
                Scale::Mobile => 420.0,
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
        Role::Alert
    }

    pub fn layout_node(&self, scale: Scale) -> LayoutNode {
        let h = self.height(scale);
        let max_w = self.max_width(scale);

        LayoutNode {
            kind: LayoutKind::Box as u32,
            axis: Axis::Row as u32,
            max: [max_w, h],
            size: [AUTO, h],
            ..LayoutNode::default()
        }
    }

    pub fn paint(&self, theme: Theme, scale: Scale) -> Paint {
        Paint::solid(self.content_color(theme, scale))
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum ToastAction {
    Close,
    Open,
}

#[derive(Debug, Default, Clone, Copy)]
pub struct Toast;

impl Reducer for Toast {
    type State = ToastState;
    type Action = ToastAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            ToastAction::Close => {
                state.open = false;
                Effect::none()
            }
            ToastAction::Open => {
                state.open = true;
                Effect::none()
            }
        }
    }
}
