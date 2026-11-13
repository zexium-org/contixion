//! Card ウィジェット。

use crate::common::resolve_color_or;
use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_layout::{AUTO, Axis, LayoutKind, LayoutNode, Paint};
use contixion_tokens::{Scale, Theme, TokenName, TokenValue, resolve};

#[derive(Debug, Clone, PartialEq, Default)]
pub struct CardState {
    pub title: String,
    pub subtitle: Option<String>,
    pub selected: bool,
    pub quiet: bool,
    pub horizontal: bool,
    pub disabled: bool,
}

impl CardState {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            ..Self::default()
        }
    }

    pub fn min_width(&self, scale: Scale) -> f32 {
        match resolve(TokenName::CardMinimumWidth, Theme::Light, scale) {
            Some(TokenValue::Length(v)) => v,
            _ => 100.0,
        }
    }

    pub fn corner_radius(&self, scale: Scale) -> f32 {
        match resolve(TokenName::CornerRadius100, Theme::Light, scale) {
            Some(TokenValue::Length(v)) => v,
            _ => 4.0,
        }
    }

    pub fn border_width(&self, scale: Scale) -> f32 {
        match resolve(TokenName::BorderWidth100, Theme::Light, scale) {
            Some(TokenValue::Length(v)) => v,
            _ => 1.0,
        }
    }

    pub fn background_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        resolve_color_or(
            Some(TokenName::BackgroundBaseColor),
            theme,
            scale,
            [1.0, 1.0, 1.0, 1.0],
        )
    }

    pub fn role(&self) -> Role {
        Role::Group
    }

    pub fn layout_node(&self, scale: Scale) -> LayoutNode {
        let min_w = self.min_width(scale);
        LayoutNode {
            kind: LayoutKind::Box as u32,
            axis: if self.horizontal {
                Axis::Row as u32
            } else {
                Axis::Column as u32
            },
            min: [min_w, AUTO],
            size: [AUTO, AUTO],
            ..LayoutNode::default()
        }
    }

    pub fn paint(&self, theme: Theme, scale: Scale) -> Paint {
        Paint::solid(self.background_color(theme, scale))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CardAction {
    ToggleSelected,
    SetSelected(bool),
    SetQuiet(bool),
}

pub struct Card;

impl Reducer for Card {
    type State = CardState;
    type Action = CardAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            CardAction::ToggleSelected => {
                if !state.disabled {
                    state.selected = !state.selected;
                }
                Effect::none()
            }
            CardAction::SetSelected(s) => {
                if !state.disabled {
                    state.selected = s;
                }
                Effect::none()
            }
            CardAction::SetQuiet(q) => {
                state.quiet = q;
                Effect::none()
            }
        }
    }
}
