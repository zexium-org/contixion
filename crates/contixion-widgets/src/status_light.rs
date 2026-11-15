//! `StatusLight` ウィジェット (SWC 準拠)。

use accesskit::Role;
use contixion_tokens::{Scale, Theme, TokenName, token_by_name};

use crate::common::{Size, resolve_color_or, resolve_length_or};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum StatusLightVariant {
    #[default]
    Neutral,
    Info,
    Positive,
    Notice,
    Negative,
    Yellow,
    Celery,
    Chartreuse,
    Cyan,
    Fuchsia,
    Indigo,
    Magenta,
    Purple,
    Seafoam,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatusLightState {
    pub label: String,
    pub variant: StatusLightVariant,
    pub size: Size,
    pub disabled: bool,
}

impl Default for StatusLightState {
    fn default() -> Self {
        Self {
            label: String::new(),
            variant: StatusLightVariant::Neutral,
            size: Size::M,
            disabled: false,
        }
    }
}

impl StatusLightState {
    #[must_use]
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            ..Self::default()
        }
    }

    #[must_use]
    pub const fn with_variant(mut self, variant: StatusLightVariant) -> Self {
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
        resolve_length_or(Some(token), Theme::Light, scale, 32.0)
    }

    #[must_use]
    pub(crate) fn dot_size(&self, scale: Scale) -> f32 {
        let token = match self.size {
            Size::S => token_by_name("status-light-dot-size-small"),
            Size::M => token_by_name("status-light-dot-size-medium"),
            Size::L => token_by_name("status-light-dot-size-large"),
            Size::XL => token_by_name("status-light-dot-size-extra-large"),
        };
        resolve_length_or(token, Theme::Light, scale, 8.0)
    }

    #[must_use]
    pub fn gap(&self, scale: Scale) -> f32 {
        let token = match self.size {
            Size::S => TokenName::TextToVisual75,
            Size::M => TokenName::TextToVisual100,
            Size::L => TokenName::TextToVisual200,
            Size::XL => TokenName::TextToVisual300,
        };
        resolve_length_or(Some(token), Theme::Light, scale, 8.0)
    }

    #[must_use]
    pub fn dot_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        if self.disabled {
            return resolve_color_or(
                token_by_name("gray-400"),
                theme,
                scale,
                [0.7, 0.7, 0.7, 1.0],
            );
        }

        let token_str = match self.variant {
            StatusLightVariant::Neutral => "neutral-visual-color",
            StatusLightVariant::Info => "informative-visual-color",
            StatusLightVariant::Positive => "positive-visual-color",
            StatusLightVariant::Notice => "notice-visual-color",
            StatusLightVariant::Negative => "negative-visual-color",
            StatusLightVariant::Yellow => "yellow-visual-color",
            StatusLightVariant::Celery => "celery-visual-color",
            StatusLightVariant::Chartreuse => "chartreuse-visual-color",
            StatusLightVariant::Cyan => "cyan-visual-color",
            StatusLightVariant::Fuchsia => "fuchsia-visual-color",
            StatusLightVariant::Indigo => "indigo-visual-color",
            StatusLightVariant::Magenta => "magenta-visual-color",
            StatusLightVariant::Purple => "purple-visual-color",
            StatusLightVariant::Seafoam => "seafoam-visual-color",
        };

        resolve_color_or(token_by_name(token_str), theme, scale, [0.2, 0.6, 0.2, 1.0])
    }

    #[must_use]
    pub const fn accesskit_role(&self) -> Role {
        Role::Status
    }
}

use crate::view::{self, View};

impl StatusLightState {
    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        View::row()
            .min_height(self.height(scale))
            .gap(self.gap(scale))
            .align_center()
            .with(view::disc(
                self.dot_size(scale),
                self.dot_color(theme, scale),
            ))
            .with(View::text(
                self.label.clone(),
                view::font(self.size, scale),
                400.0,
                view::content_color(theme, scale, self.disabled),
            ))
    }
}
