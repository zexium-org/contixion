//! Badge ウィジェット (SWC 準拠)。

use accesskit::Role;
use contixion_icons::IconName;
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BadgeState {
    pub label: String,
    pub variant: BadgeVariant,
    pub size: Size,
    pub icon: Option<IconName>,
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
    #[must_use]
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            ..Self::default()
        }
    }

    #[must_use]
    pub const fn with_variant(mut self, variant: BadgeVariant) -> Self {
        self.variant = variant;
        self
    }

    #[must_use]
    pub const fn with_size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    #[must_use]
    pub fn height(&self, scale: Scale) -> f32 {
        let token = match self.size {
            Size::S => TokenName::ComponentHeight75,
            Size::M => TokenName::ComponentHeight100,
            Size::L => TokenName::ComponentHeight200,
            Size::XL => TokenName::ComponentHeight300,
        };
        resolve_length_or(Some(token), Theme::Light, scale, 24.0)
    }

    #[must_use]
    pub(crate) fn font_size(&self, scale: Scale) -> f32 {
        let token = match self.size {
            Size::S => TokenName::FontSize75,
            Size::M => TokenName::FontSize100,
            Size::L => TokenName::FontSize200,
            Size::XL => TokenName::FontSize300,
        };
        resolve_length_or(Some(token), Theme::Light, scale, 12.0)
    }

    #[must_use]
    pub fn corner_radius(&self, scale: Scale) -> f32 {
        resolve_length_or(token_by_name("corner-radius-100"), Theme::Light, scale, 4.0)
    }

    #[must_use]
    pub(crate) fn padding_inline(&self, scale: Scale) -> f32 {
        let token = match self.size {
            Size::S => TokenName::ComponentEdgeToText75,
            Size::M => TokenName::ComponentEdgeToText100,
            Size::L => TokenName::ComponentEdgeToText200,
            Size::XL => TokenName::ComponentEdgeToText300,
        };
        resolve_length_or(Some(token), Theme::Light, scale, 8.0)
    }

    #[must_use]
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

    #[must_use]
    pub fn text_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        resolve_color_or(token_by_name("white"), theme, scale, [1.0, 1.0, 1.0, 1.0])
    }

    #[must_use]
    pub const fn accesskit_role(&self) -> Role {
        Role::Status
    }
}

use crate::view::View;

impl BadgeState {
    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let fs = self.font_size(scale);
        let fg = self.text_color(theme, scale);
        let mut v = View::row()
            .height(self.height(scale))
            .pad_x(self.padding_inline(scale))
            .gap(4.0)
            .align_center()
            .justify_center()
            .fill(self.background_color(theme, scale))
            .radius(self.corner_radius(scale));
        if let Some(name) = self.icon {
            v = v.with(View::icon(name, fs * 1.15, fg));
        }
        v.with(View::text(self.label.clone(), fs, 700.0, fg))
    }
}
