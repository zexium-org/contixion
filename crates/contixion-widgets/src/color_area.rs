//! `ColorArea` ウィジェット (SDD 準拠)。

use std::ops::{Deref, DerefMut};

use accesskit::Role;
use contixion_core::{Effect, Reducer};
#[allow(unused_imports)]
pub use contixion_design_data::components::{
    ColorAreaOptions, ColorAreaPart, ColorAreaState as SddColorAreaState,
};
use contixion_tokens::{Scale, Theme, TokenName, TokenValue, resolve, token_by_name};

use crate::common::{resolve_color_or, resolve_length_or};
use crate::view::{self, View};

#[derive(Debug, Clone, PartialEq)]
pub struct ColorAreaState {
    pub options: ColorAreaOptions,
    pub x: f32,
    pub y: f32,
    pub disabled: bool,
    pub focused: bool,
}

impl Default for ColorAreaState {
    fn default() -> Self {
        Self {
            options: ColorAreaOptions::default(),
            x: 0.0,
            y: 0.0,
            disabled: false,
            focused: false,
        }
    }
}

impl Deref for ColorAreaState {
    type Target = ColorAreaOptions;
    fn deref(&self) -> &Self::Target {
        &self.options
    }
}

impl DerefMut for ColorAreaState {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.options
    }
}

impl ColorAreaState {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn active_states(&self) -> Vec<SddColorAreaState> {
        let mut states = Vec::new();
        if self.focused {
            states.push(SddColorAreaState::KeyboardFocus);
        }
        states
    }

    #[must_use]
    pub fn width(&self, scale: Scale) -> f32 {
        match resolve(TokenName::ColorAreaWidth, Theme::Light, scale) {
            Some(TokenValue::Length(v)) => v,
            _ => 192.0,
        }
    }

    #[must_use]
    pub fn height(&self, scale: Scale) -> f32 {
        match resolve(TokenName::ColorAreaHeight, Theme::Light, scale) {
            Some(TokenValue::Length(v)) => v,
            _ => 192.0,
        }
    }

    #[must_use]
    pub fn border_width(&self, scale: Scale) -> f32 {
        match resolve(TokenName::ColorAreaBorderWidth, Theme::Light, scale) {
            Some(TokenValue::Length(v)) => v,
            _ => 1.0,
        }
    }

    #[must_use]
    pub fn border_radius(&self, scale: Scale) -> f32 {
        resolve_length_or(token_by_name("corner-radius-100"), Theme::Light, scale, 8.0)
    }

    #[must_use]
    pub(crate) fn focus_color(theme: Theme, scale: Scale) -> [f32; 4] {
        resolve_color_or(
            Some(TokenName::FocusIndicatorColor),
            theme,
            scale,
            [0.29, 0.46, 1.0, 1.0],
        )
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::Group
    }

    #[must_use]
    pub const fn accesskit_role(&self) -> Role {
        Role::Group
    }

    /// `hue` は度。面の色相。
    #[must_use]
    pub fn view_with_hue(&self, theme: Theme, scale: Scale, hue: f32) -> View {
        let (w, h) = (self.width(scale), self.height(scale));
        let r = self.border_radius(scale);
        let handle = 16.0;
        let layer = || View::boxed().size(w, h).radius(r);
        let white = view::white(theme, scale);
        let handle_node = view::ring(handle, 2.0, white)
            .target(ColorAreaPart::ColorHandle as u32)
            .at(
                self.x
                    .clamp(0.0, 1.0)
                    .mul_add(w, -(handle / 2.0))
                    .clamp(0.0, w - handle),
                (1.0 - self.y.clamp(0.0, 1.0))
                    .mul_add(h, -(handle / 2.0))
                    .clamp(0.0, h - handle),
            )
            .shadow([0.0, 0.0, 0.0, 0.4], [0.0, 0.0], 2.0, 0.0);
        let mut v = View::boxed()
            .target(ColorAreaPart::Container as u32)
            .size(w, h)
            .with(layer().gradient(white, crate::color_wheel::hue_color(hue), 0.0))
            .with(layer().gradient(
                [0.0, 0.0, 0.0, 0.0],
                [0.0, 0.0, 0.0, 1.0],
                std::f32::consts::FRAC_PI_2,
            ))
            .with(handle_node);
        if self.focused {
            v = v.with(view::focus_ring(w, h, r, Self::focus_color(theme, scale)));
        }
        v
    }

    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        self.view_with_hue(theme, scale, 0.0)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum ColorAreaAction {
    SetCoordinates(f32, f32),
    SetFocused(bool),
    SetDisabled(bool),
}

pub struct ColorArea;

impl Reducer for ColorArea {
    type State = ColorAreaState;
    type Action = ColorAreaAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            ColorAreaAction::SetCoordinates(x, y) => {
                if !state.disabled && !state.options.is_disabled {
                    state.x = x.clamp(0.0, 1.0);
                    state.y = y.clamp(0.0, 1.0);
                    state.options.x_value = Some(state.x as f64);
                    state.options.y_value = Some(state.y as f64);
                }
            }
            ColorAreaAction::SetFocused(f) => {
                state.focused = f;
            }
            ColorAreaAction::SetDisabled(d) => {
                state.disabled = d;
                state.options.is_disabled = d;
            }
        }
        Effect::none()
    }
}
