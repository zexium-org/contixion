//! `InlineAlert` ウィジェット (S2)。文中に置く、見出しと本文を持つ通知。
//!
//! 枠と記号の色は `{variant}-visual-color`、枠の太さ 2 px は tokens にない (D7)。

use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_icons::IconName;
use contixion_tokens::{Scale, Theme};

use crate::common::{Size, token_length};
use crate::view::{self, View};

/// 枠の太さ。tokens にない (D7)。
const BORDER_WIDTH: f32 = 2.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum InlineAlertVariant {
    #[default]
    Neutral,
    Informative,
    Positive,
    Notice,
    Negative,
}

impl InlineAlertVariant {
    const fn visual_token(self) -> &'static str {
        match self {
            Self::Neutral => "neutral-visual-color",
            Self::Informative => "informative-visual-color",
            Self::Positive => "positive-visual-color",
            Self::Notice => "notice-visual-color",
            Self::Negative => "negative-visual-color",
        }
    }

    const fn icon(self) -> Option<IconName> {
        match self {
            Self::Neutral => None,
            Self::Informative => Some(IconName::InfoCircle),
            Self::Positive => Some(IconName::CheckmarkCircle),
            Self::Notice => Some(IconName::AlertTriangle),
            Self::Negative => Some(IconName::AlertDiamond),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InlineAlertState {
    pub heading: String,
    pub body: String,
    pub variant: InlineAlertVariant,
    open: bool,
}

impl InlineAlertState {
    /// 開いた状態の通知。
    #[must_use]
    pub fn new(heading: impl Into<String>, body: impl Into<String>) -> Self {
        Self {
            heading: heading.into(),
            body: body.into(),
            variant: InlineAlertVariant::Neutral,
            open: true,
        }
    }

    #[must_use]
    pub const fn with_variant(mut self, variant: InlineAlertVariant) -> Self {
        self.variant = variant;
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
        let accent = view::token_color(self.variant.visual_token(), theme, scale);
        let color = view::content_color(theme, scale, false);
        let font = view::font(Size::M, scale);
        let text = View::column()
            .gap(4.0)
            .with(View::text(self.heading.as_str(), font, 700.0, color))
            .with(View::text(self.body.as_str(), font, 400.0, color));
        View::row()
            .pad_all(16.0)
            .gap(12.0)
            .fill(view::token_color("background-layer-2-color", theme, scale))
            .border(BORDER_WIDTH, accent)
            .radius(token_length("corner-radius-100", scale, 4.0))
            .with_all(
                self.variant
                    .icon()
                    .map(|name| View::icon(name, font * 1.3, accent)),
            )
            .with(text)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InlineAlertAction {
    Open,
    Close,
}

#[derive(Debug, Default, Clone, Copy)]
pub struct InlineAlert;

impl Reducer for InlineAlert {
    type State = InlineAlertState;
    type Action = InlineAlertAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        state.open = matches!(action, InlineAlertAction::Open);
        Effect::none()
    }
}
