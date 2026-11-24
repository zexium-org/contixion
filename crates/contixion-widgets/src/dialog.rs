//! Dialog ウィジェット (SDD `standard-dialog` 準拠)。

use std::ops::{Deref, DerefMut};

use crate::tokens::{Scale, Theme, TokenName};
use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_design_data::components::StandardDialogOptions;
use contixion_icons::IconName;

use crate::common::{resolve_color_or, resolve_length_or};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DialogState {
    pub options: StandardDialogOptions,
    pub open: bool,
    pub dismissable: bool,
}

impl Default for DialogState {
    fn default() -> Self {
        Self {
            options: StandardDialogOptions::default(),
            open: true,
            dismissable: true,
        }
    }
}

impl Deref for DialogState {
    type Target = StandardDialogOptions;
    fn deref(&self) -> &Self::Target {
        &self.options
    }
}

impl DerefMut for DialogState {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.options
    }
}

impl DialogState {
    #[must_use]
    pub fn new(headline: impl Into<String>) -> Self {
        Self {
            options: StandardDialogOptions {
                title: Some(headline.into()),
                ..StandardDialogOptions::default()
            },
            ..Self::default()
        }
    }

    #[must_use]
    pub fn min_width(&self, scale: Scale) -> f32 {
        resolve_length_or(
            Some(TokenName::AlertDialogMinimumWidth),
            Theme::Light,
            scale,
            288.0,
        )
    }

    #[must_use]
    pub fn max_width(&self, scale: Scale) -> f32 {
        resolve_length_or(
            Some(TokenName::AlertDialogMaximumWidth),
            Theme::Light,
            scale,
            480.0,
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
        Role::Dialog
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DialogAction {
    Dismiss,
    Open,
}

#[derive(Debug, Default, Clone, Copy)]
pub struct Dialog;

impl Reducer for Dialog {
    type State = DialogState;
    type Action = DialogAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            DialogAction::Dismiss => {
                if state.dismissable {
                    state.open = false;
                }
            }
            DialogAction::Open => {
                state.open = true;
            }
        }
        Effect::none()
    }
}

use crate::view::{self, View};

impl DialogState {
    #[must_use]
    pub fn view_with(&self, theme: Theme, scale: Scale, content: Vec<View>) -> View {
        if !self.open {
            return View::empty();
        }
        let fs = view::font(crate::common::Size::L, scale);
        let color = self.content_color(theme, scale);
        let mut head = View::row().between().align_center().with(View::text(
            self.title.as_deref().unwrap_or_default(),
            fs * 1.25,
            700.0,
            color,
        ));
        if self.dismissable {
            head = head.with(View::icon(IconName::Close, fs * 1.2, color));
        }
        view::surface(theme, scale)
            .min_width(self.min_width(scale))
            .max_width(self.max_width(scale))
            .pad_all(24.0)
            .gap(16.0)
            .stretch()
            .radius(16.0)
            .with(head)
            .with(
                View::boxed()
                    .height(1.0)
                    .fill(view::gray(200, theme, scale)),
            )
            .with_all(content)
    }

    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        self.view_with(theme, scale, Vec::new())
    }
}
