//! Accordion ウィジェット。

use crate::common::resolve_color_or;
use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_layout::{AUTO, Axis, LayoutKind, LayoutNode, Paint};
use contixion_tokens::{Scale, Theme, TokenName, TokenValue, resolve};

use crate::Size;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccordionItem {
    pub title: String,
    pub content: String,
}

impl AccordionItem {
    pub fn new(title: impl Into<String>, content: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            content: content.into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct AccordionState {
    pub items: Vec<AccordionItem>,
    pub open_indexes: Vec<usize>,
    pub size: Size,
    pub disabled: bool,
}

impl Default for AccordionState {
    fn default() -> Self {
        Self {
            items: Vec::new(),
            open_indexes: Vec::new(),
            size: Size::M,
            disabled: false,
        }
    }
}

impl AccordionState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn header_height(&self, scale: Scale) -> f32 {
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

    pub fn divider_thickness(&self, scale: Scale) -> f32 {
        match resolve(TokenName::DividerThicknessSmall, Theme::Light, scale) {
            Some(TokenValue::Length(v)) => v,
            _ => 1.0,
        }
    }

    pub fn content_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        resolve_color_or(
            Some(TokenName::NeutralContentColorDefault),
            theme,
            scale,
            [0.15, 0.15, 0.15, 1.0],
        )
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
        Role::Region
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
        Paint::solid(self.content_color(theme, scale))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AccordionAction {
    Toggle(usize),
    SetDisabled(bool),
}

pub struct Accordion;

impl Reducer for Accordion {
    type State = AccordionState;
    type Action = AccordionAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            AccordionAction::Toggle(idx) => {
                if !state.disabled {
                    if let Some(pos) = state.open_indexes.iter().position(|&i| i == idx) {
                        state.open_indexes.remove(pos);
                    } else {
                        state.open_indexes.push(idx);
                        state.open_indexes.sort_unstable();
                    }
                }
                Effect::none()
            }
            AccordionAction::SetDisabled(disabled) => {
                state.disabled = disabled;
                Effect::none()
            }
        }
    }
}
