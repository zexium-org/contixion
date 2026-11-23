//! `StatusLight` ウィジェット (SDD 準拠)。

use std::ops::{Deref, DerefMut};

use accesskit::Role;
pub use contixion_design_data::components::{
    StatusLightOptions, StatusLightPart, StatusLightSize, StatusLightVariant,
};
use contixion_tokens::{Scale, Theme, TokenName, token_by_name};

use crate::common::{Size, resolve_color_or, resolve_length_or};
use crate::view::{self, View};

impl From<Size> for StatusLightSize {
    fn from(size: Size) -> Self {
        match size {
            Size::S => Self::S,
            Size::M => Self::M,
            Size::L => Self::L,
            Size::XL => Self::Xl,
        }
    }
}

impl From<StatusLightSize> for Size {
    fn from(size: StatusLightSize) -> Self {
        match size {
            StatusLightSize::S => Self::S,
            StatusLightSize::M => Self::M,
            StatusLightSize::L => Self::L,
            StatusLightSize::Xl => Self::XL,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct StatusLightState {
    pub options: StatusLightOptions,
    pub disabled: bool,
}

impl Deref for StatusLightState {
    type Target = StatusLightOptions;

    fn deref(&self) -> &Self::Target {
        &self.options
    }
}

impl DerefMut for StatusLightState {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.options
    }
}

impl StatusLightState {
    #[must_use]
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            options: StatusLightOptions {
                label: Some(label.into()),
                ..StatusLightOptions::default()
            },
            disabled: false,
        }
    }

    #[must_use]
    pub fn label(&self) -> &str {
        self.options.label.as_deref().unwrap_or("")
    }

    #[must_use]
    pub const fn with_variant(mut self, variant: StatusLightVariant) -> Self {
        self.options.variant = variant;
        self
    }

    #[must_use]
    pub fn with_size(mut self, size: impl Into<StatusLightSize>) -> Self {
        self.options.size = size.into();
        self
    }

    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    #[must_use]
    pub fn height(&self, scale: Scale) -> f32 {
        let token = match self.options.size {
            StatusLightSize::S => TokenName::ComponentHeight75,
            StatusLightSize::M => TokenName::ComponentHeight100,
            StatusLightSize::L => TokenName::ComponentHeight200,
            StatusLightSize::Xl => TokenName::ComponentHeight300,
        };
        resolve_length_or(Some(token), Theme::Light, scale, 32.0)
    }

    #[must_use]
    pub(crate) fn dot_size(&self, scale: Scale) -> f32 {
        let token = match self.options.size {
            StatusLightSize::S => token_by_name("status-light-dot-size-small"),
            StatusLightSize::M => token_by_name("status-light-dot-size-medium"),
            StatusLightSize::L => token_by_name("status-light-dot-size-large"),
            StatusLightSize::Xl => token_by_name("status-light-dot-size-extra-large"),
        };
        resolve_length_or(token, Theme::Light, scale, 8.0)
    }

    #[must_use]
    pub fn gap(&self, scale: Scale) -> f32 {
        let token = match self.options.size {
            StatusLightSize::S => TokenName::TextToVisual75,
            StatusLightSize::M => TokenName::TextToVisual100,
            StatusLightSize::L => TokenName::TextToVisual200,
            StatusLightSize::Xl => TokenName::TextToVisual300,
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

        let token_str = match self.options.variant {
            StatusLightVariant::Neutral | StatusLightVariant::Gray | StatusLightVariant::Silver => {
                "neutral-visual-color"
            }
            StatusLightVariant::Informative | StatusLightVariant::Blue => {
                "informative-visual-color"
            }
            StatusLightVariant::Accent => "accent-visual-color",
            StatusLightVariant::Positive | StatusLightVariant::Green => "positive-visual-color",
            StatusLightVariant::Notice | StatusLightVariant::Orange => "notice-visual-color",
            StatusLightVariant::Negative | StatusLightVariant::Red => "negative-visual-color",
            StatusLightVariant::Yellow
            | StatusLightVariant::Cinnamon
            | StatusLightVariant::Brown => "yellow-visual-color",
            StatusLightVariant::Celery => "celery-visual-color",
            StatusLightVariant::Chartreuse => "chartreuse-visual-color",
            StatusLightVariant::Indigo => "indigo-visual-color",
            StatusLightVariant::Magenta => "magenta-visual-color",
            StatusLightVariant::Fuchsia | StatusLightVariant::Pink => "fuchsia-visual-color",
            StatusLightVariant::Purple => "purple-visual-color",
            StatusLightVariant::Seafoam
            | StatusLightVariant::Turquoise
            | StatusLightVariant::Cyan => "seafoam-visual-color",
        };

        resolve_color_or(token_by_name(token_str), theme, scale, [0.2, 0.6, 0.2, 1.0])
    }

    #[must_use]
    pub const fn accesskit_role(&self) -> Role {
        Role::Status
    }

    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        View::row()
            .target(StatusLightPart::Container as u32)
            .min_height(self.height(scale))
            .gap(self.gap(scale))
            .align_center()
            .with(
                view::disc(self.dot_size(scale), self.dot_color(theme, scale))
                    .target(StatusLightPart::Dot as u32),
            )
            .with(
                View::text(
                    self.label().to_owned(),
                    view::font(Size::from(self.options.size), scale),
                    400.0,
                    view::content_color(theme, scale, self.disabled),
                )
                .target(StatusLightPart::Label as u32),
            )
    }
}
