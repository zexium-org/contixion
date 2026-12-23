//! Swatch ウィジェット (SDD 準拠)。

use contixion_design_data::components::SwatchShape;
use std::ops::{Deref, DerefMut};

use crate::tokens::{Scale, Theme, TokenName, TokenValue, resolve};
use accesskit::Role;
use contixion_core::{Effect, Reducer};
pub use contixion_design_data::components::{SwatchCornerRounding, SwatchOptions, SwatchSize};
use contixion_design_data::components::{SwatchPart, SwatchState as SddSwatchState};

use crate::common::resolve_color_or;
use crate::view::{self, View};

#[derive(Debug, Clone, PartialEq)]
pub struct SwatchState {
    pub options: SwatchOptions,
    pub color: [f32; 4],
    pub hovered: bool,
    pub focused: bool,
    pub active: bool,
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
            hovered: false,
            focused: false,
            active: false,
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
    pub fn with_options(mut self, options: SwatchOptions) -> Self {
        self.options = options;
        self
    }

    #[must_use]
    pub const fn with_color(mut self, color: [f32; 4]) -> Self {
        self.color = color;
        self
    }

    #[must_use]
    pub const fn with_corner_rounding(mut self, rounding: SwatchCornerRounding) -> Self {
        self.options.corner_rounding = rounding;
        self
    }

    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.options.is_disabled = disabled;
        self
    }

    #[must_use]
    pub const fn with_selected(mut self, selected: bool) -> Self {
        self.options.is_selected = selected;
        self
    }

    #[must_use]
    pub const fn with_shape(mut self, shape: SwatchShape) -> Self {
        self.options.shape = shape;
        self
    }

    #[must_use]
    pub fn with_size(mut self, size: impl Into<SwatchSize>) -> Self {
        self.options.size = size.into();
        self
    }

    #[must_use]
    pub fn active_states(&self) -> Vec<SddSwatchState> {
        let mut states = Vec::new();
        if self.is_disabled {
            states.push(SddSwatchState::Disabled);
        }
        states
    }

    #[must_use]
    pub fn size_dimension(&self, scale: Scale) -> f32 {
        let tok = match self.size {
            SwatchSize::Xs | SwatchSize::S => TokenName::SwatchSizeSmall,
            SwatchSize::M => TokenName::SwatchSizeMedium,
            SwatchSize::L => TokenName::SwatchSizeLarge,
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
        let (width, color) = if self.is_selected {
            (2.0, view::gray(900, theme, scale))
        } else {
            (1.0, self.border_color(theme, scale))
        };
        let rad = match self.options.corner_rounding {
            SwatchCornerRounding::None => 0.0,
            SwatchCornerRounding::Full => d / 2.0,
            SwatchCornerRounding::Partial => (d / 4.0).min(8.0),
        };
        let inner = 2.0f32.mul_add(-width, d).max(0.0);
        View::boxed()
            .target(SwatchPart::Container as u32)
            .size(d, d)
            .radius(rad)
            .border(width, color)
            .with(
                View::boxed()
                    .size(inner, inner)
                    .radius((rad - width).max(0.0))
                    .fill(self.color),
            )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SwatchAction {
    ToggleSelected,
    SetSelected(bool),
    SetHovered(bool),
    SetFocused(bool),
    SetActive(bool),
    SetDisabled(bool),
}

pub struct Swatch;

contixion_widgets_core::impl_interactive!(SwatchState, Swatch, SwatchAction {
    set_hovered => SetHovered,
    set_active => SetActive,
    set_focused => SetFocused,
});

impl Reducer for Swatch {
    type State = SwatchState;
    type Action = SwatchAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            SwatchAction::SetDisabled(disabled) => {
                state.options.is_disabled = disabled;
                if disabled {
                    state.hovered = false;
                    state.focused = false;
                    state.active = false;
                }
            }
            _ if state.is_disabled => {}
            SwatchAction::ToggleSelected => state.options.is_selected = !state.options.is_selected,
            SwatchAction::SetSelected(selected) => state.options.is_selected = selected,
            SwatchAction::SetHovered(hovered) => state.hovered = hovered,
            SwatchAction::SetFocused(focused) => state.focused = focused,
            SwatchAction::SetActive(active) => state.active = active,
        }
        Effect::none()
    }
}
