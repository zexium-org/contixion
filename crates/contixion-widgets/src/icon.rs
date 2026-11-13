//! Icon ウィジェット (SWC 準拠)。

use accesskit::Role;
use contixion_layout::{LayoutKind, LayoutNode, Paint};
use contixion_tokens::{Scale, Theme, TokenName};

use crate::common::{Size, resolve_color_or, resolve_length_or};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IconState {
    pub name: String,
    pub size: Size,
    pub label: Option<String>,
}

impl Default for IconState {
    fn default() -> Self {
        Self {
            name: String::new(),
            size: Size::M,
            label: None,
        }
    }
}

impl IconState {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            ..Self::default()
        }
    }

    pub fn with_size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    pub fn with_label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn dimension(&self, scale: Scale) -> f32 {
        let token = match self.size {
            Size::S => TokenName::WorkflowIconSize75,
            Size::M => TokenName::WorkflowIconSize100,
            Size::L => TokenName::WorkflowIconSize200,
            Size::XL => TokenName::WorkflowIconSize300,
        };
        resolve_length_or(Some(token), Theme::Light, scale, 20.0)
    }

    pub fn fill_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        resolve_color_or(
            contixion_tokens::token_by_name("neutral-content-color-default"),
            theme,
            scale,
            [0.2, 0.2, 0.2, 1.0],
        )
    }

    pub fn layout_node(&self, scale: Scale) -> LayoutNode {
        let dim = self.dimension(scale);
        LayoutNode {
            kind: LayoutKind::Box as u32,
            size: [dim, dim],
            min: [dim, dim],
            max: [dim, dim],
            ..LayoutNode::default()
        }
    }

    pub fn paint(&self, theme: Theme, scale: Scale) -> Paint {
        let color = self.fill_color(theme, scale);
        Paint::solid(color)
    }

    pub fn accesskit_role(&self) -> Role {
        if self.label.is_some() {
            Role::Image
        } else {
            Role::GenericContainer
        }
    }
}
