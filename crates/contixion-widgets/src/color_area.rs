//! `ColorArea` ウィジェット (SDD 準拠)。

use std::ops::{Deref, DerefMut};

use crate::tokens::{Scale, Theme, TokenName, TokenValue, resolve, token_by_name};
use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_design_data::components::{
    ColorAreaOptions, ColorAreaPart, ColorAreaState as SddColorAreaState,
};

use crate::common::{resolve_color_or, resolve_length_or};
use crate::num::f64_f32;
use crate::view::{self, View};

#[derive(Debug, Clone, PartialEq, Default)]
pub struct ColorAreaState {
    pub options: ColorAreaOptions,
    pub focused: bool,
    pub hovered: bool,
    pub active: bool,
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
    /// `0.0..=1.0` に正規化した横座標。`options.x_value` を単一の保持先とする。
    #[must_use]
    pub fn x(&self) -> f32 {
        self.options.x_value.map_or(0.0, f64_f32).clamp(0.0, 1.0)
    }

    /// `0.0..=1.0` に正規化した縦座標。`options.y_value` を単一の保持先とする。
    #[must_use]
    pub fn y(&self) -> f32 {
        self.options.y_value.map_or(0.0, f64_f32).clamp(0.0, 1.0)
    }

    pub fn set_coordinates(&mut self, x: f32, y: f32) {
        self.options.x_value = Some(f64::from(x.clamp(0.0, 1.0)));
        self.options.y_value = Some(f64::from(y.clamp(0.0, 1.0)));
    }

    #[must_use]
    pub fn with_coordinates(mut self, x: f32, y: f32) -> Self {
        self.set_coordinates(x, y);
        self
    }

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
                self.x().mul_add(w, -(handle / 2.0)).clamp(0.0, w - handle),
                (1.0 - self.y())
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
    SetHovered(bool),
    SetActive(bool),
    SetDisabled(bool),
}

pub struct ColorArea;

contixion_widgets_core::impl_interactive!(ColorAreaState, ColorArea, ColorAreaAction {
    set_hovered => SetHovered,
    set_active => SetActive,
    set_focused => SetFocused,
});

impl Reducer for ColorArea {
    type State = ColorAreaState;
    type Action = ColorAreaAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            ColorAreaAction::SetCoordinates(x, y) => {
                if !state.options.is_disabled {
                    state.set_coordinates(x, y);
                }
            }
            ColorAreaAction::SetFocused(f) => {
                state.focused = f;
            }
            ColorAreaAction::SetHovered(h) => {
                state.hovered = h && !state.options.is_disabled;
            }
            ColorAreaAction::SetActive(a) => {
                state.active = a && !state.options.is_disabled;
            }
            ColorAreaAction::SetDisabled(d) => {
                state.options.is_disabled = d;
                if d {
                    state.hovered = false;
                    state.active = false;
                }
            }
        }
        Effect::none()
    }
}
