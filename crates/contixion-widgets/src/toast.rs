//! Toast ウィジェット (SDD 準拠)。

use contixion_design_data::components::ToastVariant;
use std::ops::{Deref, DerefMut};

use crate::tokens::{Scale, Theme, TokenName, token_by_name};
use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_design_data::components::ToastOptions;
use contixion_icons::IconName;

use crate::common::{resolve_color_or, resolve_length_or};

#[derive(Debug, Clone, PartialEq)]
pub struct ToastState {
    pub options: ToastOptions,
    pub open: bool,
}

impl Default for ToastState {
    fn default() -> Self {
        Self {
            options: ToastOptions::default(),
            open: true,
        }
    }
}

impl Deref for ToastState {
    type Target = ToastOptions;
    fn deref(&self) -> &Self::Target {
        &self.options
    }
}

impl DerefMut for ToastState {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.options
    }
}

impl ToastState {
    #[must_use]
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            options: ToastOptions {
                text: Some(message.into()),
                ..ToastOptions::default()
            },
            ..Self::default()
        }
    }

    #[must_use]
    pub fn with_options(mut self, options: ToastOptions) -> Self {
        self.options = options;
        self
    }

    #[must_use]
    pub const fn with_open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    #[must_use]
    pub fn with_text(mut self, text: impl Into<String>) -> Self {
        self.options.text = Some(text.into());
        self
    }

    #[must_use]
    pub fn with_action_label(mut self, label: impl Into<String>) -> Self {
        self.options.action_label = Some(label.into());
        self
    }

    #[must_use]
    pub const fn with_auto_dismissible(mut self, auto_dismissible: bool) -> Self {
        self.options.is_auto_dismissible = auto_dismissible;
        self
    }

    #[must_use]
    pub const fn with_timeout(mut self, timeout: f64) -> Self {
        self.options.timeout = Some(timeout);
        self
    }

    #[must_use]
    pub const fn with_variant(mut self, variant: ToastVariant) -> Self {
        self.options.variant = variant;
        self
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
            .with(View::text(
                self.text.as_deref().unwrap_or_default(),
                fs,
                400.0,
                color,
            ))
            .with(View::icon(IconName::Close, fs * 1.2, color))
    }
}
