//! Dialog ウィジェット (SWC 準拠)。

use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_layout::{AUTO, Axis, LayoutKind, LayoutNode, Paint};
use contixion_tokens::{Scale, Theme, TokenName};

use crate::common::{resolve_color_or, resolve_length_or};

#[derive(Debug, Clone, PartialEq)]
pub struct DialogState {
    pub headline: String,
    pub open: bool,
    pub dismissable: bool,
}

impl Default for DialogState {
    fn default() -> Self {
        Self {
            headline: String::new(),
            open: true,
            dismissable: true,
        }
    }
}

impl DialogState {
    pub fn new(headline: impl Into<String>) -> Self {
        Self {
            headline: headline.into(),
            ..Self::default()
        }
    }

    pub fn min_width(&self, scale: Scale) -> f32 {
        resolve_length_or(
            Some(TokenName::AlertDialogMinimumWidth),
            Theme::Light,
            scale,
            288.0,
        )
    }

    pub fn max_width(&self, scale: Scale) -> f32 {
        resolve_length_or(
            Some(TokenName::AlertDialogMaximumWidth),
            Theme::Light,
            scale,
            480.0,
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

    pub fn layout_node(&self, scale: Scale) -> LayoutNode {
        let min_w = self.min_width(scale);
        let max_w = self.max_width(scale);

        LayoutNode {
            kind: LayoutKind::Box as u32,
            axis: Axis::Column as u32,
            min: [min_w, AUTO],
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
pub enum DialogAction {
    Dismiss,
    Open,
}

#[derive(Debug, Default, Clone, Copy)]
pub struct Dialog;

impl Reducer for Dialog {
    type State = DialogState;
    type Action = DialogAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            DialogAction::Dismiss => {
                if state.dismissable {
                    state.open = false;
                }
                Effect::none()
            }
            DialogAction::Open => {
                state.open = true;
                Effect::none()
            }
        }
    }
}
