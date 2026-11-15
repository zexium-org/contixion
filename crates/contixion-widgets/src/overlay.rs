//! Overlay ウィジェット (SWC 準拠)。

use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_tokens::{Scale, Theme, TokenName, token_by_name};

use crate::common::{resolve_color_or, resolve_length_or};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OverlayState {
    pub open: bool,
    pub modal: bool,
    pub receive_focus: bool,
}

impl Default for OverlayState {
    fn default() -> Self {
        Self {
            open: false,
            modal: false,
            receive_focus: true,
        }
    }
}

impl OverlayState {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn background_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        resolve_color_or(
            Some(TokenName::OverlayColor),
            theme,
            scale,
            [0.0, 0.0, 0.0, 0.4],
        )
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::Window
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OverlayAction {
    Open,
    Close,
    Toggle,
}

#[derive(Debug, Default, Clone, Copy)]
pub struct Overlay;

impl Reducer for Overlay {
    type State = OverlayState;
    type Action = OverlayAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            OverlayAction::Open => {
                state.open = true;
            }
            OverlayAction::Close => {
                state.open = false;
            }
            OverlayAction::Toggle => {
                state.open = !state.open;
            }
        }
        Effect::none()
    }
}

use crate::view::{self, View};

impl OverlayState {
    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        if !self.open {
            return View::empty();
        }
        View::boxed()
            .size(view::PREVIEW[0], view::PREVIEW[1])
            .fill({
                let [r, g, b, _] = self.background_color(theme, scale);
                [
                    r,
                    g,
                    b,
                    resolve_length_or(token_by_name("overlay-opacity"), theme, scale, 0.4),
                ]
            })
    }
}
