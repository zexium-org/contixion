//! Popover ウィジェット (SWC 準拠)。

use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_tokens::{Scale, Theme, TokenName};

use crate::common::{resolve_color_or, resolve_length_or};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum PopoverPlacement {
    #[default]
    Bottom,
    Top,
    Left,
    Right,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PopoverState {
    pub open: bool,
    pub tip: bool,
    pub placement: PopoverPlacement,
}

impl Default for PopoverState {
    fn default() -> Self {
        Self {
            open: false,
            tip: false,
            placement: PopoverPlacement::Bottom,
        }
    }
}

impl PopoverState {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn tip_height(&self, scale: Scale) -> f32 {
        resolve_length_or(Some(TokenName::PopoverTipHeight), Theme::Light, scale, 8.0)
    }

    #[must_use]
    pub fn tip_width(&self, scale: Scale) -> f32 {
        resolve_length_or(Some(TokenName::PopoverTipWidth), Theme::Light, scale, 16.0)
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
        Role::Group
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PopoverAction {
    Open,
    Close,
    Toggle,
    SetPlacement(PopoverPlacement),
}

#[derive(Debug, Default, Clone, Copy)]
pub struct Popover;

impl Reducer for Popover {
    type State = PopoverState;
    type Action = PopoverAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            PopoverAction::Open => {
                state.open = true;
            }
            PopoverAction::Close => {
                state.open = false;
            }
            PopoverAction::Toggle => {
                state.open = !state.open;
            }
            PopoverAction::SetPlacement(p) => {
                state.placement = p;
            }
        }
        Effect::none()
    }
}

use crate::view::{self, View};

impl PopoverState {
    #[must_use]
    pub fn view_with(&self, theme: Theme, scale: Scale, content: Vec<View>) -> View {
        if !self.open {
            return View::empty();
        }
        view::surface(theme, scale)
            .min_size(120.0, 64.0)
            .pad_all(16.0)
            .gap(8.0)
            .with_all(content)
    }

    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        self.view_with(theme, scale, Vec::new())
    }
}
