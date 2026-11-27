//! `ColorWheel` ウィジェット (SDD 準拠)。

use std::ops::{Deref, DerefMut};

use crate::tokens::{Scale, Theme, TokenName, TokenValue, resolve, token_by_name};
use accesskit::Role;
use contixion_core::{Effect, Reducer};
pub use contixion_design_data::components::{
    ColorWheelOptions, ColorWheelPart, ColorWheelState as SddColorWheelState,
};

use crate::common::{resolve_color_or, resolve_length_or};
use crate::num::{f32_u32, f64_f32};
use crate::view::{self, View};

#[derive(Debug, Clone, PartialEq)]
pub struct ColorWheelState {
    pub options: ColorWheelOptions,
    pub focused: bool,
    pub hovered: bool,
    pub active: bool,
}

impl Deref for ColorWheelState {
    type Target = ColorWheelOptions;
    fn deref(&self) -> &Self::Target {
        &self.options
    }
}

impl DerefMut for ColorWheelState {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.options
    }
}

impl Default for ColorWheelState {
    fn default() -> Self {
        let opts = ColorWheelOptions {
            max_value: 360.0,
            min_value: 0.0,
            step: 1.0,
            value: Some(0.0),
            ..Default::default()
        };
        Self {
            options: opts,
            focused: false,
            hovered: false,
            active: false,
        }
    }
}

impl ColorWheelState {
    /// 度 (`0.0..360.0`)。`options.value` を単一の保持先とする。
    #[must_use]
    pub fn hue(&self) -> f32 {
        self.options.value.map_or(0.0, f64_f32)
    }

    pub fn set_hue(&mut self, hue: f32) {
        self.options.value = Some(f64::from(hue.rem_euclid(360.0)));
    }

    #[must_use]
    pub fn with_hue(mut self, hue: f32) -> Self {
        self.set_hue(hue);
        self
    }

    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn active_states(&self) -> Vec<SddColorWheelState> {
        let mut states = Vec::new();
        if self.focused {
            states.push(SddColorWheelState::KeyboardFocus);
        }
        states
    }

    #[must_use]
    pub fn width(&self, scale: Scale) -> f32 {
        match resolve(TokenName::ColorWheelWidth, Theme::Light, scale) {
            Some(TokenValue::Length(v)) => v,
            _ => 192.0,
        }
    }

    #[must_use]
    pub fn area_margin(&self, scale: Scale) -> f32 {
        match resolve(TokenName::ColorWheelColorAreaMargin, Theme::Light, scale) {
            Some(TokenValue::Length(v)) => v,
            _ => 12.0,
        }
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
        Role::Slider
    }

    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        const DOTS: usize = 120;
        let d = self.width(scale);
        let t = resolve_length_or(
            token_by_name("color-control-track-width"),
            Theme::Light,
            scale,
            24.0,
        );
        let r = (d - t) / 2.0;
        let turn = self.hue() / 360.0;
        let handle = View::boxed()
            .target(ColorWheelPart::ColorHandle as u32)
            .size(t, t)
            .radius(t / 2.0)
            .fill(hue_color(self.hue()))
            .border(3.0, view::white(theme, scale))
            .shadow([0.0, 0.0, 0.0, 0.4], [0.0, 0.0], 2.0, 0.0);
        let v = View::boxed()
            .target(ColorWheelPart::Container as u32)
            .size(d, d)
            .with_all(
                view::arc_dots(d, r, t, 0.0, 1.0, DOTS, |turn| hue_color(turn * 360.0))
                    .into_iter()
                    .map(|dot| dot.target(ColorWheelPart::Track as u32)),
            )
            .with(view::on_circle(d, r, turn, t, handle));
        if self.focused {
            v.with(view::focus_ring(
                d,
                d,
                d / 2.0,
                Self::focus_color(theme, scale),
            ))
        } else {
            v
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum ColorWheelAction {
    SetHue(f32),
    SetFocused(bool),
    SetHovered(bool),
    SetActive(bool),
    SetDisabled(bool),
}

pub struct ColorWheel;

contixion_widgets_core::impl_interactive!(ColorWheelState, ColorWheel, ColorWheelAction {
    set_hovered => SetHovered,
    set_active => SetActive,
    set_focused => SetFocused,
});

impl Reducer for ColorWheel {
    type State = ColorWheelState;
    type Action = ColorWheelAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            ColorWheelAction::SetHue(h) => {
                if !state.options.is_disabled {
                    state.set_hue(h);
                }
            }
            ColorWheelAction::SetFocused(f) => {
                state.focused = f;
            }
            ColorWheelAction::SetHovered(h) => {
                state.hovered = h && !state.options.is_disabled;
            }
            ColorWheelAction::SetActive(a) => {
                state.active = a && !state.options.is_disabled;
            }
            ColorWheelAction::SetDisabled(d) => {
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

/// 色相 (度) から不透明な RGBA を返す。彩度・明度は最大。
#[must_use]
pub fn hue_color(hue: f32) -> [f32; 4] {
    let sector = hue.rem_euclid(360.0) / 60.0;
    let ramp = 1.0 - (sector % 2.0 - 1.0).abs();
    let (r, g, b) = match f32_u32(sector) {
        0 => (1.0, ramp, 0.0),
        1 => (ramp, 1.0, 0.0),
        2 => (0.0, 1.0, ramp),
        3 => (0.0, ramp, 1.0),
        4 => (ramp, 0.0, 1.0),
        _ => (1.0, 0.0, ramp),
    };
    [r, g, b, 1.0]
}
