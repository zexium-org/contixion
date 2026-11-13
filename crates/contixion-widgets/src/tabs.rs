//! Tabs ウィジェット。

use crate::common::resolve_color_or;
use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_layout::{AUTO, Axis, LayoutKind, LayoutNode, Paint};
use contixion_tokens::{Scale, Theme, TokenName, TokenValue, resolve};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TabItem {
    pub label: String,
    pub disabled: bool,
}

impl TabItem {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            disabled: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct TabsState {
    pub items: Vec<TabItem>,
    pub selected_index: usize,
    pub compact: bool,
    pub vertical: bool,
    pub quiet: bool,
}

impl TabsState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn item_height(&self, scale: Scale) -> f32 {
        let tok = if self.compact {
            TokenName::TabItemCompactHeightMedium
        } else {
            TokenName::TabItemHeightMedium
        };
        match resolve(tok, Theme::Light, scale) {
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
        Role::TabList
    }

    pub fn layout_node(&self, scale: Scale) -> LayoutNode {
        let h = self.item_height(scale);
        LayoutNode {
            kind: LayoutKind::Box as u32,
            axis: if self.vertical {
                Axis::Column as u32
            } else {
                Axis::Row as u32
            },
            size: if self.vertical {
                [AUTO, AUTO]
            } else {
                [AUTO, h]
            },
            ..LayoutNode::default()
        }
    }

    pub fn paint(&self, theme: Theme, scale: Scale) -> Paint {
        Paint::solid(self.accent_color(theme, scale))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TabsAction {
    SelectTab(usize),
    SetCompact(bool),
}

pub struct Tabs;

impl Reducer for Tabs {
    type State = TabsState;
    type Action = TabsAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            TabsAction::SelectTab(idx) => {
                state.selected_index = idx;
                Effect::none()
            }
            TabsAction::SetCompact(c) => {
                state.compact = c;
                Effect::none()
            }
        }
    }
}
