//! Badge ウィジェット (SWC 準拠)。

use accesskit::Role;
use contixion_layout::{AUTO, Align, Axis, Justify, LayoutKind, LayoutNode, Paint};
use contixion_tokens::{Scale, Theme, TokenName, token_by_name};

use crate::common::{Size, resolve_color_or, resolve_length_or};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum BadgeVariant {
    #[default]
    Neutral,
    Informative,
    Positive,
    Notice,
    Negative,
    Subdued,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BadgeState {
    pub label: String,
    pub variant: BadgeVariant,
    pub size: Size,
    pub icon: Option<String>,
}

impl Default for BadgeState {
    fn default() -> Self {
        Self {
            label: String::new(),
            variant: BadgeVariant::Neutral,
            size: Size::M,
            icon: None,
        }
    }
}

impl BadgeState {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            ..Self::default()
        }
    }

    pub fn with_variant(mut self, variant: BadgeVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn with_size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    pub fn height(&self, scale: Scale) -> f32 {
        let token = match self.size {
            Size::S => TokenName::ComponentHeight75,
            Size::M => TokenName::ComponentHeight100,
            Size::L => TokenName::ComponentHeight200,
            Size::XL => TokenName::ComponentHeight300,
        };
        resolve_length_or(Some(token), Theme::Light, scale, 24.0)
    }

    pub fn font_size(&self, scale: Scale) -> f32 {
        let token = match self.size {
            Size::S => TokenName::FontSize75,
            Size::M => TokenName::FontSize100,
            Size::L => TokenName::FontSize200,
            Size::XL => TokenName::FontSize300,
        };
        resolve_length_or(Some(token), Theme::Light, scale, 12.0)
    }

    pub fn corner_radius(&self, scale: Scale) -> f32 {
        resolve_length_or(token_by_name("corner-radius-100"), Theme::Light, scale, 4.0)
    }

    pub fn padding_inline(&self, scale: Scale) -> f32 {
        let token = match self.size {
            Size::S => TokenName::ComponentEdgeToText75,
            Size::M => TokenName::ComponentEdgeToText100,
            Size::L => TokenName::ComponentEdgeToText200,
            Size::XL => TokenName::ComponentEdgeToText300,
        };
        resolve_length_or(Some(token), Theme::Light, scale, 8.0)
    }

    pub fn background_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        let token_str = match self.variant {
            BadgeVariant::Neutral | BadgeVariant::Subdued => {
                "neutral-subdued-background-color-default"
            }
            BadgeVariant::Informative => "informative-background-color-default",
            BadgeVariant::Positive => "positive-background-color-default",
            BadgeVariant::Notice => "notice-background-color-default",
            BadgeVariant::Negative => "negative-background-color-default",
        };

        resolve_color_or(token_by_name(token_str), theme, scale, [0.2, 0.4, 0.8, 1.0])
    }

    pub fn text_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        resolve_color_or(token_by_name("white"), theme, scale, [1.0, 1.0, 1.0, 1.0])
    }

    pub fn layout_node(&self, scale: Scale) -> LayoutNode {
        let h = self.height(scale);
        let pad = self.padding_inline(scale);

        LayoutNode {
            kind: LayoutKind::Stack as u32,
            axis: Axis::Row as u32,
            align: Align::Center as u32,
            justify: Justify::Center as u32,
            size: [AUTO, h],
            padding: [pad, 0.0, pad, 0.0],
            ..LayoutNode::default()
        }
    }

    pub fn paint(&self, theme: Theme, scale: Scale) -> Paint {
        let r = self.corner_radius(scale);
        let bg = self.background_color(theme, scale);

        Paint {
            corner_radius: [r; 4],
            ..Paint::solid(bg)
        }
    }

    pub fn accesskit_role(&self) -> Role {
        Role::Status
    }
}
