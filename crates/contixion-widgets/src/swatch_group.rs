//! SwatchGroup ウィジェット。

use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_layout::{AUTO, Axis, LayoutKind, LayoutNode, Paint};
use contixion_tokens::{Scale, Theme, TokenName, TokenValue, resolve};

use crate::Size;
use crate::common::resolve_color_or;

#[derive(Debug, Clone, PartialEq)]
pub struct SwatchGroupItem {
    pub value: String,
    pub color: [f32; 4],
}

impl SwatchGroupItem {
    pub fn new(value: impl Into<String>, color: [f32; 4]) -> Self {
        Self {
            value: value.into(),
            color,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct SwatchGroupState {
    pub items: Vec<SwatchGroupItem>,
    pub selected: Option<String>,
    pub size: Size,
    pub disabled: bool,
}

impl Default for SwatchGroupState {
    fn default() -> Self {
        Self {
            items: Vec::new(),
            selected: None,
            size: Size::M,
            disabled: false,
        }
    }
}

impl SwatchGroupState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn swatch_size(&self, scale: Scale) -> f32 {
        let tok = match self.size {
            Size::S => TokenName::SwatchSizeSmall,
            Size::M => TokenName::SwatchSizeMedium,
            Size::L | Size::XL => TokenName::SwatchSizeLarge,
        };
        match resolve(tok, Theme::Light, scale) {
            Some(TokenValue::Length(v)) => v,
            _ => 32.0,
        }
    }

    pub fn border_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        resolve_color_or(
            Some(TokenName::SwatchBorderColor),
            theme,
            scale,
            [0.0, 0.0, 0.0, 1.0],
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
        Paint::solid(self.border_color(theme, scale))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SwatchGroupAction {
    Select(String),
    ClearSelection,
}

pub struct SwatchGroup;

impl Reducer for SwatchGroup {
    type State = SwatchGroupState;
    type Action = SwatchGroupAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            SwatchGroupAction::Select(val) => {
                if !state.disabled {
                    state.selected = Some(val);
                }
                Effect::none()
            }
            SwatchGroupAction::ClearSelection => {
                if !state.disabled {
                    state.selected = None;
                }
                Effect::none()
            }
        }
    }
}
