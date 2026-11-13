//! TopNav ウィジェット。

use crate::common::resolve_color_or;
use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_layout::{AUTO, Axis, LayoutKind, LayoutNode, Paint};
use contixion_tokens::{Scale, Theme, TokenName, TokenValue, resolve};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TopNavItem {
    pub label: String,
    pub href: Option<String>,
}

impl TopNavItem {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            href: None,
        }
    }

    pub fn with_href(label: impl Into<String>, href: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            href: Some(href.into()),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct TopNavState {
    pub items: Vec<TopNavItem>,
    pub selected_index: Option<usize>,
    pub quiet: bool,
}

impl TopNavState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn item_height(&self, scale: Scale) -> f32 {
        match resolve(TokenName::TabItemHeightMedium, Theme::Light, scale) {
            Some(TokenValue::Length(v)) => v,
            _ => 48.0,
        }
    }

    pub fn indicator_thickness(&self, scale: Scale) -> f32 {
        match resolve(
            TokenName::TabSelectionIndicatorThickness,
            Theme::Light,
            scale,
        ) {
            Some(TokenValue::Length(v)) => v,
            _ => 2.0,
        }
    }

    pub fn accent_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        resolve_color_or(
            Some(TokenName::AccentContentColorDefault),
            theme,
            scale,
            [0.23, 0.39, 0.98, 1.0],
        )
    }

    pub fn role(&self) -> Role {
        Role::Navigation
    }

    pub fn layout_node(&self, scale: Scale) -> LayoutNode {
        let h = self.item_height(scale);
        LayoutNode {
            kind: LayoutKind::Box as u32,
            axis: Axis::Row as u32,
            size: [AUTO, h],
            ..LayoutNode::default()
        }
    }

    pub fn paint(&self, theme: Theme, scale: Scale) -> Paint {
        Paint::solid(self.accent_color(theme, scale))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TopNavAction {
    Select(usize),
}

pub struct TopNav;

impl Reducer for TopNav {
    type State = TopNavState;
    type Action = TopNavAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            TopNavAction::Select(idx) => {
                state.selected_index = Some(idx);
                Effect::none()
            }
        }
    }
}
