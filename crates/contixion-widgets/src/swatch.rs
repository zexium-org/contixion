//! Swatch ウィジェット (SDD 準拠)。

use std::ops::{Deref, DerefMut};

use accesskit::Role;
use contixion_core::{Effect, Reducer};
#[allow(unused_imports)]
pub use contixion_design_data::components::{
    SwatchCornerRounding, SwatchOptions, SwatchPart, SwatchShape, SwatchSize,
    SwatchState as SddSwatchState, SwatchValue,
};
use contixion_tokens::{Scale, Theme, TokenName, TokenValue, resolve};

use crate::Size;
use crate::common::resolve_color_or;
use crate::view::{self, View};

impl From<Size> for SwatchSize {
    fn from(s: Size) -> Self {
        match s {
            Size::S => SwatchSize::S,
            Size::M => SwatchSize::M,
            Size::L | Size::XL => SwatchSize::L,
        }
    }
}

impl From<SwatchSize> for Size {
    fn from(s: SwatchSize) -> Self {
        match s {
            SwatchSize::Xs | SwatchSize::S => Size::S,
            SwatchSize::M => Size::M,
            SwatchSize::L => Size::L,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct SwatchState {
    pub options: SwatchOptions,
    pub color: [f32; 4],
    pub selected: bool,
    pub disabled: bool,
    pub size: Size,
}

impl Deref for SwatchState {
    type Target = SwatchOptions;
    fn deref(&self) -> &Self::Target {
        &self.options
    }
}

impl DerefMut for SwatchState {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.options
    }
}

impl Default for SwatchState {
    fn default() -> Self {
        Self {
            options: SwatchOptions::default(),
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
    pub fn active_states(&self) -> Vec<SddSwatchState> {
        let mut states = Vec::new();
        if self.disabled || self.options.is_disabled {
            states.push(SddSwatchState::Disabled);
        }
        states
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

    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let d = self.size_dimension(scale);
        let is_sel = self.selected || self.options.is_selected;
        let (width, color) = if is_sel {
            (2.0, view::gray(900, theme, scale))
        } else {
            (1.0, self.border_color(theme, scale))
        };
        let rad = match self.options.corner_rounding {
            SwatchCornerRounding::None => 0.0,
            SwatchCornerRounding::Full => d / 2.0,
            SwatchCornerRounding::Partial => (d / 4.0).min(8.0),
        };
        View::boxed()
            .target(SwatchPart::Container as u32)
            .size(d, d)
            .radius(rad)
            .fill(self.color)
            .border(width, color)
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
                if !state.disabled && !state.options.is_disabled {
                    state.selected = !state.selected;
                    state.options.is_selected = state.selected;
                }
            }
            SwatchAction::SetSelected(s) => {
                if !state.disabled && !state.options.is_disabled {
                    state.selected = s;
                    state.options.is_selected = s;
                }
            }
            SwatchAction::SetDisabled(d) => {
                state.disabled = d;
                state.options.is_disabled = d;
            }
        }
        Effect::none()
    }
}
