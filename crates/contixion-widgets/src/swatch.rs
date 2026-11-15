//! Swatch ウィジェット。

use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_tokens::{Scale, Theme, TokenName, TokenValue, resolve};

use crate::Size;
use crate::common::resolve_color_or;

#[derive(Debug, Clone, PartialEq)]
pub struct SwatchState {
    pub color: [f32; 4],
    pub selected: bool,
    pub disabled: bool,
    pub size: Size,
}

impl Default for SwatchState {
    fn default() -> Self {
        Self {
            color: [1.0, 1.0, 1.0, 1.0],
            selected: false,
            disabled: false,
            size: Size::M,
        }
    }
}

impl SwatchState {
    #[must_use]
    pub fn new(color: [f32; 4]) -> Self {
        Self {
            color,
            ..Self::default()
        }
    }

    #[must_use]
    pub fn size_dimension(&self, scale: Scale) -> f32 {
        let tok = match self.size {
            Size::S => TokenName::SwatchSizeSmall,
            Size::M => TokenName::SwatchSizeMedium,
            Size::L | Size::XL => TokenName::SwatchSizeLarge,
        };
        match resolve(tok, Theme::Light, scale) {
            Some(TokenValue::Length(v)) => v,
            _ => 32.0,
        }
    }

    #[must_use]
    pub fn border_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        resolve_color_or(
            Some(TokenName::SwatchBorderColor),
            theme,
            scale,
            [0.0, 0.0, 0.0, 1.0],
        )
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::Button
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SwatchAction {
    ToggleSelected,
    SetSelected(bool),
    SetDisabled(bool),
}

pub struct Swatch;

impl Reducer for Swatch {
    type State = SwatchState;
    type Action = SwatchAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            SwatchAction::ToggleSelected => {
                if !state.disabled {
                    state.selected = !state.selected;
                }
            }
            SwatchAction::SetSelected(s) => {
                if !state.disabled {
                    state.selected = s;
                }
            }
            SwatchAction::SetDisabled(d) => {
                state.disabled = d;
            }
        }
        Effect::none()
    }
}

use crate::view::{self, View};

impl SwatchState {
    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let d = self.size_dimension(scale);
        let (width, color) = if self.selected {
            (2.0, view::gray(900, theme, scale))
        } else {
            (1.0, self.border_color(theme, scale))
        };
        View::boxed()
            .size(d, d)
            .radius((d / 4.0).min(8.0))
            .fill(self.color)
            .border(width, color)
    }
}
