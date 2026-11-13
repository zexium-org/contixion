//! Sidenav ウィジェット。

use crate::common::resolve_color_or;
use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_layout::{AUTO, Axis, LayoutKind, LayoutNode, Paint};
use contixion_tokens::{Scale, Theme, TokenName, TokenValue, resolve};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SidenavItem {
    pub label: String,
    pub value: String,
}

impl SidenavItem {
    pub fn new(label: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            value: value.into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct SidenavState {
    pub items: Vec<SidenavItem>,
    pub selected_index: Option<usize>,
    pub disabled: bool,
}

impl SidenavState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn item_height(&self, scale: Scale) -> f32 {
        match resolve(TokenName::ComponentHeight100, Theme::Light, scale) {
            Some(TokenValue::Length(v)) => v,
            _ => 32.0,
        }
    }

    pub fn corner_radius(&self, scale: Scale) -> f32 {
        match resolve(TokenName::CornerRadius100, Theme::Light, scale) {
            Some(TokenValue::Length(v)) => v,
            _ => 4.0,
        }
    }

    pub fn hover_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        resolve_color_or(
            Some(TokenName::NeutralContentColorHover),
            theme,
            scale,
            [0.07, 0.07, 0.07, 1.0],
        )
    }

    pub fn role(&self) -> Role {
        Role::Navigation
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
        Paint::solid(self.hover_color(theme, scale))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SidenavAction {
    Select(usize),
}

pub struct Sidenav;

impl Reducer for Sidenav {
    type State = SidenavState;
    type Action = SidenavAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            SidenavAction::Select(idx) => {
                if !state.disabled {
                    state.selected_index = Some(idx);
                }
                Effect::none()
            }
        }
    }
}
