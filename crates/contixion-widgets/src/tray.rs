//! Tray ウィジェット (SWC 準拠)。

use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_tokens::{Scale, Theme, TokenName};

use crate::common::{resolve_color_or, resolve_length_or};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrayState {
    pub open: bool,
}

impl Default for TrayState {
    fn default() -> Self {
        Self { open: true }
    }
}

impl TrayState {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn top_to_content_area(&self, scale: Scale) -> f32 {
        resolve_length_or(
            Some(TokenName::TrayTopToContentArea),
            Theme::Light,
            scale,
            match scale {
                Scale::Desktop => 4.0,
                Scale::Mobile => 5.0,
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
        Role::Dialog
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TrayAction {
    Close,
    Open,
}

#[derive(Debug, Default, Clone, Copy)]
pub struct Tray;

impl Reducer for Tray {
    type State = TrayState;
    type Action = TrayAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            TrayAction::Close => {
                state.open = false;
            }
            TrayAction::Open => {
                state.open = true;
            }
        }
        Effect::none()
    }
}

use crate::view::{self, View};

impl TrayState {
    #[must_use]
    pub fn view_with(&self, theme: Theme, scale: Scale, content: Vec<View>) -> View {
        if !self.open {
            return View::empty();
        }
        view::surface(theme, scale)
            .radii([16.0, 16.0, 0.0, 0.0])
            .min_size(320.0, 120.0)
            .pad(24.0, self.top_to_content_area(scale), 24.0, 24.0)
            .gap(8.0)
            .with_all(content)
    }

    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        self.view_with(theme, scale, Vec::new())
    }
}
