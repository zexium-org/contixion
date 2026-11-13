//! Divider ウィジェット (SWC 準拠)。

use accesskit::Role;
use contixion_layout::{AUTO, LayoutKind, LayoutNode, Paint};
use contixion_tokens::{Scale, Theme, TokenName, token_by_name};

use crate::common::{Size, resolve_color_or, resolve_length_or};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum DividerOrientation {
    #[default]
    Horizontal,
    Vertical,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DividerState {
    pub size: Size,
    pub orientation: DividerOrientation,
}

impl Default for DividerState {
    fn default() -> Self {
        Self {
            size: Size::M,
            orientation: DividerOrientation::Horizontal,
        }
    }
}

impl DividerState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn vertical() -> Self {
        Self {
            orientation: DividerOrientation::Vertical,
            ..Self::default()
        }
    }

    pub fn with_size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    pub fn thickness(&self, scale: Scale) -> f32 {
        let token = match self.size {
            Size::S => TokenName::DividerThicknessSmall,
            Size::M => TokenName::DividerThicknessMedium,
            Size::L | Size::XL => TokenName::DividerThicknessLarge,
        };
        resolve_length_or(Some(token), Theme::Light, scale, 2.0)
    }

    pub fn color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        let token_str = match self.size {
            Size::L | Size::XL => "gray-800",
            _ => "gray-300",
        };
        resolve_color_or(token_by_name(token_str), theme, scale, [0.8, 0.8, 0.8, 1.0])
    }

    pub fn layout_node(&self, scale: Scale) -> LayoutNode {
        let t = self.thickness(scale);
        let (size, min) = match self.orientation {
            DividerOrientation::Horizontal => (
                [AUTO, t],
                [
                    resolve_length_or(
                        token_by_name("divider-horizontal-minimum-width"),
                        Theme::Light,
                        scale,
                        200.0,
                    ),
                    t,
                ],
            ),
            DividerOrientation::Vertical => (
                [t, AUTO],
                [
                    t,
                    resolve_length_or(
                        token_by_name("divider-vertical-minimum-height"),
                        Theme::Light,
                        scale,
                        200.0,
                    ),
                ],
            ),
        };

        LayoutNode {
            kind: LayoutKind::Box as u32,
            size,
            min,
            ..LayoutNode::default()
        }
    }

    pub fn paint(&self, theme: Theme, scale: Scale) -> Paint {
        let c = self.color(theme, scale);
        let t = self.thickness(scale);
        Paint {
            corner_radius: [t / 2.0; 4],
            ..Paint::solid(c)
        }
    }

    pub fn accesskit_role(&self) -> Role {
        Role::Splitter
    }
}
