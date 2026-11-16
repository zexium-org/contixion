//! Toast ウィジェット (SWC 準拠)。

use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_icons::IconName;
use contixion_tokens::{Scale, Theme, TokenName, token_by_name};

use crate::common::{resolve_color_or, resolve_length_or};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToastState {
    pub message: String,
    pub open: bool,
    pub timeout: Option<u64>,
}

impl Default for ToastState {
    fn default() -> Self {
        Self {
            message: String::new(),
            open: true,
            timeout: Some(6000),
        }
    }
}

impl ToastState {
    #[must_use]
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            ..Self::default()
        }
    }

    #[must_use]
    pub fn height(&self, scale: Scale) -> f32 {
        resolve_length_or(
            Some(TokenName::ToastHeight),
            Theme::Light,
            scale,
            match scale {
                Scale::Desktop => 52.0,
                Scale::Mobile => 60.0,
            },
        )
    }

    #[must_use]
    pub fn max_width(&self, scale: Scale) -> f32 {
        resolve_length_or(
            Some(TokenName::ToastMaximumWidth),
            Theme::Light,
            scale,
            match scale {
                Scale::Desktop => 336.0,
                Scale::Mobile => 420.0,
            },
        )
    }

    #[must_use]
    pub fn content_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        resolve_color_or(
            Some(TokenName::NeutralContentColorDefault),
            theme,
            scale,
            [0.15, 0.15, 0.15, 1.0],
        )
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::Alert
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ToastAction {
    Close,
    Open,
}

#[derive(Debug, Default, Clone, Copy)]
pub struct Toast;

impl Reducer for Toast {
    type State = ToastState;
    type Action = ToastAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            ToastAction::Close => {
                state.open = false;
            }
            ToastAction::Open => {
                state.open = true;
            }
        }
        Effect::none()
    }
}

use crate::view::{self, View};

impl ToastState {
    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        if !self.open {
            return View::empty();
        }
        let fs = view::font(crate::common::Size::M, scale);
        let color = view::gray(50, theme, scale);
        View::row()
            .min_height(self.height(scale))
            .max_width(self.max_width(scale))
            .pad_x(16.0)
            .gap(16.0)
            .align_center()
            .fill(view::gray(800, theme, scale))
            .radius(resolve_length_or(
                token_by_name("corner-radius-100"),
                Theme::Light,
                scale,
                8.0,
            ))
            .with(View::text(self.message.clone(), fs, 400.0, color))
            .with(View::icon(IconName::Close, fs * 1.2, color))
    }
}
