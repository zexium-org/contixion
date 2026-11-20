//! `AlertBanner` ウィジェット (SWC)。画面上部に出す通知帯。
//!
//! 寸法: 幅 `alert-banner-width`、最小高さ `alert-banner-minimum-height`、
//! 文字の上下の余白 `alert-banner-top-to-text` と `alert-banner-bottom-to-text`。
//! 背景色は `Neutral` が `neutral-background-color-default`、`Info` が `informative-background-color-default`、
//! `Negative` が `negative-background-color-default`。前景は白。

use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_icons::IconName;
use contixion_tokens::{Scale, Theme};

use crate::common::{Size, token_length};
use crate::view::{self, View};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AlertBannerVariant {
    #[default]
    Neutral,
    Info,
    Negative,
}

impl AlertBannerVariant {
    const fn icon(self) -> Option<IconName> {
        match self {
            Self::Neutral => None,
            Self::Info => Some(IconName::InfoCircle),
            Self::Negative => Some(IconName::AlertTriangle),
        }
    }

    const fn background_token(self) -> &'static str {
        match self {
            Self::Neutral => "neutral-background-color-default",
            Self::Info => "informative-background-color-default",
            Self::Negative => "negative-background-color-default",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AlertBannerState {
    pub text: String,
    pub variant: AlertBannerVariant,
    pub dismissible: bool,
    open: bool,
}

impl AlertBannerState {
    /// 閉じた状態の帯。SWC の `open` の既定値に従う。
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            variant: AlertBannerVariant::Neutral,
            dismissible: false,
            open: false,
        }
    }

    #[must_use]
    pub const fn with_variant(mut self, variant: AlertBannerVariant) -> Self {
        self.variant = variant;
        self
    }

    #[must_use]
    pub const fn with_dismissible(mut self, dismissible: bool) -> Self {
        self.dismissible = dismissible;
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
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        if !self.open {
            return View::empty();
        }
        let font = view::font(Size::M, scale);
        let color = view::white(theme, scale);
        let top = token_length("alert-banner-top-to-text", scale, 18.0);
        let bottom = token_length("alert-banner-bottom-to-text", scale, 20.0);
        let icon = self
            .variant
            .icon()
            .map(|name| View::icon(name, font * 1.3, color));
        let close = self
            .dismissible
            .then(|| View::icon(IconName::Close, font * 1.2, color));
        View::row()
            .min_height(token_length("alert-banner-minimum-height", scale, 56.0))
            .max_width(token_length("alert-banner-width", scale, 832.0))
            .pad(16.0, top, 16.0, bottom)
            .gap(12.0)
            .align_center()
            .fill(view::token_color(
                self.variant.background_token(),
                theme,
                scale,
            ))
            .radius(token_length("corner-radius-100", scale, 4.0))
            .with_all(icon)
            .with(View::text(self.text.as_str(), font, 400.0, color).grow(1.0))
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
