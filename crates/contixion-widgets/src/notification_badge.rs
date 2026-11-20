//! `NotificationBadge` ウィジェット (S2)。件数、または件数のない点を示す小さな丸み付きの印。
//!
//! 大きさは tokens にない (D7)。`height` が `Size` ごとの高さを持ち、点の直径は高さの半分。
//! 件数が `max` を超えると `{max}+` と表示する。

use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_tokens::{Scale, Theme};

use crate::common::Size;
use crate::view::{self, View};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum NotificationBadgeVariant {
    #[default]
    Accent,
    Informative,
    Neutral,
    Negative,
}

impl NotificationBadgeVariant {
    const fn background_token(self) -> &'static str {
        match self {
            Self::Accent => "accent-background-color-default",
            Self::Informative => "informative-background-color-default",
            Self::Neutral => "neutral-background-color-default",
            Self::Negative => "negative-background-color-default",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NotificationBadgeState {
    /// `None` は件数のない点。
    pub value: Option<u32>,
    pub max: u32,
    pub size: Size,
    pub variant: NotificationBadgeVariant,
}

impl Default for NotificationBadgeState {
    fn default() -> Self {
        Self {
            value: None,
            max: 99,
            size: Size::M,
            variant: NotificationBadgeVariant::Accent,
        }
    }
}

impl NotificationBadgeState {
    #[must_use]
    pub fn new(value: Option<u32>) -> Self {
        Self {
            value,
            ..Self::default()
        }
    }

    #[must_use]
    pub const fn with_max(mut self, max: u32) -> Self {
        self.max = max;
        self
    }

    #[must_use]
    pub const fn with_size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    #[must_use]
    pub const fn with_variant(mut self, variant: NotificationBadgeVariant) -> Self {
        self.variant = variant;
        self
    }

    /// 表示する文字。点なら `None`。
    #[must_use]
    pub fn text(&self) -> Option<String> {
        self.value.map(|value| {
            if value > self.max {
                format!("{}+", self.max)
            } else {
                value.to_string()
            }
        })
    }

    #[must_use]
    pub const fn height(&self) -> f32 {
        match self.size {
            Size::S => 16.0,
            Size::M => 18.0,
            Size::L => 20.0,
            Size::XL => 22.0,
        }
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::Status
    }

    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let height = self.height();
        let background = view::token_color(self.variant.background_token(), theme, scale);
        let root = View::row().align_center().justify_center();
        match self.text() {
            Some(text) => root
                .height(height)
                .min_width(height)
                .pad_x(height * 0.3)
                .radius(height)
                .fill(background)
                .with(View::text(
                    text,
                    height * 0.65,
                    700.0,
                    view::white(theme, scale),
                )),
            None => root.with(view::disc(height / 2.0, background)),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotificationBadgeAction {
    SetValue(Option<u32>),
    /// 点なら 1、件数があれば 1 足す。上限は `u32::MAX`。
    Increment,
    SetMax(u32),
}

#[derive(Debug, Default, Clone, Copy)]
pub struct NotificationBadge;

impl Reducer for NotificationBadge {
    type State = NotificationBadgeState;
    type Action = NotificationBadgeAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            NotificationBadgeAction::SetValue(value) => state.value = value,
            NotificationBadgeAction::Increment => {
                state.value = Some(state.value.map_or(1, |value| value.saturating_add(1)));
            }
            NotificationBadgeAction::SetMax(max) => state.max = max,
        }
        Effect::none()
    }
}
