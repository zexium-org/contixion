//! `AlertBanner` ウィジェット (SDD 準拠)。画面上部に出す通知帯。
//!
//! 寸法: 幅 `alert-banner-width`、最小高さ `alert-banner-minimum-height`、
//! 文字の上下の余白 `alert-banner-top-to-text` と `alert-banner-bottom-to-text`。
//! 背景色は `Neutral` が `neutral-background-color-default`、`Informative` が `informative-background-color-default`、
//! `Negative` が `negative-background-color-default`。前景は白。

use std::ops::{Deref, DerefMut};

use accesskit::Role;
use contixion_core::{Effect, Reducer};
pub use contixion_design_data::components::AlertBannerVariant;
use contixion_design_data::components::{AlertBannerOptions, AlertBannerPart};
use contixion_icons::IconName;
use contixion_tokens::{Scale, Theme};

use crate::common::{Size, token_length};
use crate::view::{self, View};

const fn variant_icon(variant: AlertBannerVariant) -> Option<IconName> {
    match variant {
        AlertBannerVariant::Neutral => None,
        AlertBannerVariant::Informative | AlertBannerVariant::Accent => Some(IconName::InfoCircle),
        AlertBannerVariant::Negative => Some(IconName::AlertTriangle),
    }
}

const fn variant_background_token(variant: AlertBannerVariant) -> &'static str {
    match variant {
        AlertBannerVariant::Neutral => "neutral-background-color-default",
        AlertBannerVariant::Informative => "informative-background-color-default",
        AlertBannerVariant::Negative => "negative-background-color-default",
        AlertBannerVariant::Accent => "accent-background-color-default",
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AlertBannerState {
    pub options: AlertBannerOptions,
    pub text: String,
    pub variant: AlertBannerVariant,
    pub dismissible: bool,
    open: bool,
}

impl Deref for AlertBannerState {
    type Target = AlertBannerOptions;
    fn deref(&self) -> &Self::Target {
        &self.options
    }
}

impl DerefMut for AlertBannerState {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.options
    }
}

impl AlertBannerState {
    /// 閉じた状態の帯。SWC の `open` の既定値に従う。
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        let t = text.into();
        let opts = AlertBannerOptions {
            text: Some(t.clone()),
            variant: AlertBannerVariant::Neutral,
            ..Default::default()
        };
        Self {
            options: opts,
            text: t,
            variant: AlertBannerVariant::Neutral,
            dismissible: false,
            open: false,
        }
    }

    #[must_use]
    pub const fn with_variant(mut self, variant: AlertBannerVariant) -> Self {
        self.variant = variant;
        self.options.variant = variant;
        self
    }

    #[must_use]
    pub const fn with_dismissible(mut self, dismissible: bool) -> Self {
        self.dismissible = dismissible;
        self.options.is_dismissible = dismissible;
        self
    }

    #[must_use]
    pub const fn with_open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    #[must_use]
    pub const fn is_open(&self) -> bool {
        self.open
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::Alert
    }

    #[must_use]
    pub const fn accesskit_role(&self) -> Role {
        Role::Alert
    }

    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        if !self.open {
            return View::empty();
        }
        let font = view::font(Size::M, scale);
        let color = view::white(theme, scale);
        let top = token_length("alert-banner-top-to-text", scale, 18.0);
        let bottom = token_length("alert-banner-bottom-to-text", scale, 20.0);
        let icon = variant_icon(self.variant)
            .map(|name| View::icon(name, font * 1.3, color).target(AlertBannerPart::Icon as u32));
        let close = (self.dismissible || self.options.is_dismissible).then(|| {
            View::icon(IconName::Close, font * 1.2, color)
                .target(AlertBannerPart::CloseButton as u32)
        });
        View::row()
            .target(AlertBannerPart::Container as u32)
            .min_height(token_length("alert-banner-minimum-height", scale, 56.0))
            .max_width(token_length("alert-banner-width", scale, 832.0))
            .pad(16.0, top, 16.0, bottom)
            .gap(12.0)
            .align_center()
            .fill(view::token_color(
                variant_background_token(self.variant),
                theme,
                scale,
            ))
            .radius(token_length("corner-radius-100", scale, 4.0))
            .with_all(icon)
            .with(
                View::text(self.text.as_str(), font, 400.0, color)
                    .target(AlertBannerPart::Text as u32)
                    .grow(1.0),
            )
            .with_all(close)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AlertBannerAction {
    Open,
    Close,
}

#[derive(Debug, Default, Clone, Copy)]
pub struct AlertBanner;

impl Reducer for AlertBanner {
    type State = AlertBannerState;
    type Action = AlertBannerAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        state.open = matches!(action, AlertBannerAction::Open);
        Effect::none()
    }
}
