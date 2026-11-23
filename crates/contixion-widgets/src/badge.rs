//! Badge ウィジェット (SDD 準拠)。

use std::ops::{Deref, DerefMut};

use accesskit::Role;
pub use contixion_design_data::components::{
    BadgeOptions, BadgePart, BadgeSize, BadgeStyle, BadgeVariant,
};
use contixion_icons::IconName;
use contixion_tokens::{Scale, Theme, TokenName, token_by_name};

use crate::common::{Size, resolve_color_or, resolve_length_or};
use crate::view::View;

impl From<Size> for BadgeSize {
    fn from(size: Size) -> Self {
        match size {
            Size::S => Self::S,
            Size::M => Self::M,
            Size::L => Self::L,
            Size::XL => Self::Xl,
        }
    }
}

impl From<BadgeSize> for Size {
    fn from(size: BadgeSize) -> Self {
        match size {
            BadgeSize::S => Self::S,
            BadgeSize::M => Self::M,
            BadgeSize::L => Self::L,
            BadgeSize::Xl => Self::XL,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct BadgeState {
    pub options: BadgeOptions,
    pub icon: Option<IconName>,
}

impl Deref for BadgeState {
    type Target = BadgeOptions;

    fn deref(&self) -> &Self::Target {
        &self.options
    }
}

impl DerefMut for BadgeState {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.options
    }
}

impl BadgeState {
    #[must_use]
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            options: BadgeOptions {
                label: Some(label.into()),
                ..BadgeOptions::default()
            },
            icon: None,
        }
    }

    #[must_use]
    pub fn label(&self) -> &str {
        self.options.label.as_deref().unwrap_or("")
    }

    #[must_use]
    pub const fn with_variant(mut self, variant: BadgeVariant) -> Self {
        self.options.variant = variant;
        self
    }

    #[must_use]
    pub const fn with_style(mut self, style: BadgeStyle) -> Self {
        self.options.style = style;
        self
    }

    #[must_use]
    pub fn with_size(mut self, size: impl Into<BadgeSize>) -> Self {
        self.options.size = size.into();
        self
    }

    #[must_use]
    pub const fn with_icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    #[must_use]
    pub fn height(&self, scale: Scale) -> f32 {
        let token = match self.options.size {
            BadgeSize::S => TokenName::ComponentHeight75,
            BadgeSize::M => TokenName::ComponentHeight100,
            BadgeSize::L => TokenName::ComponentHeight200,
            BadgeSize::Xl => TokenName::ComponentHeight300,
        };
        resolve_length_or(Some(token), Theme::Light, scale, 24.0)
    }

    #[must_use]
    pub(crate) fn font_size(&self, scale: Scale) -> f32 {
        let token = match self.options.size {
            BadgeSize::S => TokenName::FontSize75,
            BadgeSize::M => TokenName::FontSize100,
            BadgeSize::L => TokenName::FontSize200,
            BadgeSize::Xl => TokenName::FontSize300,
        };
        resolve_length_or(Some(token), Theme::Light, scale, 12.0)
    }

    #[must_use]
    pub fn corner_radius(&self, scale: Scale) -> f32 {
        resolve_length_or(token_by_name("corner-radius-100"), Theme::Light, scale, 4.0)
    }

    #[must_use]
    pub(crate) fn padding_inline(&self, scale: Scale) -> f32 {
        let token = match self.options.size {
            BadgeSize::S => TokenName::ComponentEdgeToText75,
            BadgeSize::M => TokenName::ComponentEdgeToText100,
            BadgeSize::L => TokenName::ComponentEdgeToText200,
            BadgeSize::Xl => TokenName::ComponentEdgeToText300,
        };
        resolve_length_or(Some(token), Theme::Light, scale, 8.0)
    }

    #[must_use]
    pub fn background_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        let token_str = match self.options.variant {
            BadgeVariant::Neutral | BadgeVariant::Gray => {
                "neutral-subdued-background-color-default"
            }
            BadgeVariant::Informative | BadgeVariant::Blue => {
                "informative-background-color-default"
            }
            BadgeVariant::Positive | BadgeVariant::Green => "positive-background-color-default",
            BadgeVariant::Notice | BadgeVariant::Orange => "notice-background-color-default",
            BadgeVariant::Negative | BadgeVariant::Red => "negative-background-color-default",
            _ => "neutral-subdued-background-color-default",
        };

        resolve_color_or(token_by_name(token_str), theme, scale, [0.2, 0.4, 0.8, 1.0])
    }

    #[must_use]
    pub fn text_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        resolve_color_or(token_by_name("white"), theme, scale, [1.0, 1.0, 1.0, 1.0])
    }

    #[must_use]
    pub const fn accesskit_role(&self) -> Role {
        Role::Status
    }

    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let fs = self.font_size(scale);
        let fg = self.text_color(theme, scale);
        let mut v = View::row()
            .target(BadgePart::Container as u32)
            .height(self.height(scale))
            .pad_x(self.padding_inline(scale))
            .gap(4.0)
            .align_center()
            .justify_center()
            .fill(self.background_color(theme, scale))
            .radius(self.corner_radius(scale));
        if let Some(name) = self.icon {
            v = v.with(View::icon(name, fs * 1.15, fg).target(BadgePart::Icon as u32));
        }
        v.with(View::text(self.label().to_owned(), fs, 700.0, fg).target(BadgePart::Label as u32))
    }
}
