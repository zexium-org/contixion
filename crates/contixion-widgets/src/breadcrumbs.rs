//! Breadcrumbs ウィジェット。

use crate::common::resolve_color_or;
use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_layout::{AUTO, Axis, LayoutKind, LayoutNode, Paint};
use contixion_tokens::{Scale, Theme, TokenName, TokenValue, resolve};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BreadcrumbItem {
    pub label: String,
    pub href: Option<String>,
}

impl BreadcrumbItem {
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
pub struct BreadcrumbsState {
    pub items: Vec<BreadcrumbItem>,
    pub selected_index: Option<usize>,
    pub compact: bool,
    pub disabled: bool,
}

impl BreadcrumbsState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn height(&self, scale: Scale) -> f32 {
        let tok = if self.compact {
            TokenName::BreadcrumbsHeightCompact
        } else {
            TokenName::BreadcrumbsHeight
        };
        match resolve(tok, Theme::Light, scale) {
            Some(TokenValue::Length(v)) => v,
            _ => 40.0,
        }
    }

    pub fn start_edge_to_text(&self, scale: Scale) -> f32 {
        match resolve(TokenName::BreadcrumbsStartEdgeToText, Theme::Light, scale) {
            Some(TokenValue::Length(v)) => v,
            _ => 9.0,
        }
    }

    pub fn content_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        resolve_color_or(
            Some(TokenName::NeutralSubduedContentColorDefault),
            theme,
            scale,
            [0.31, 0.31, 0.31, 1.0],
        )
    }

    pub fn role(&self) -> Role {
        Role::Navigation
    }

    pub fn layout_node(&self, scale: Scale) -> LayoutNode {
        let h = self.height(scale);
        LayoutNode {
            kind: LayoutKind::Box as u32,
            axis: Axis::Row as u32,
            size: [AUTO, h],
            ..LayoutNode::default()
        }
    }

    pub fn paint(&self, theme: Theme, scale: Scale) -> Paint {
        Paint::solid(self.content_color(theme, scale))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BreadcrumbsAction {
    Select(usize),
    SetCompact(bool),
}

pub struct Breadcrumbs;

impl Reducer for Breadcrumbs {
    type State = BreadcrumbsState;
    type Action = BreadcrumbsAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            BreadcrumbsAction::Select(idx) => {
                if !state.disabled {
                    state.selected_index = Some(idx);
                }
                Effect::none()
            }
            BreadcrumbsAction::SetCompact(compact) => {
                state.compact = compact;
                Effect::none()
            }
        }
    }
}
