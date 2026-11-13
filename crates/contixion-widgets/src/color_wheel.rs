//! ColorWheel ウィジェット。

use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_tokens::{Scale, Theme, TokenName, TokenValue, resolve};

use crate::common::resolve_color_or;

#[derive(Debug, Clone, PartialEq)]
pub struct ColorWheelState {
    pub hue: f32,
    pub disabled: bool,
    pub focused: bool,
}

impl Default for ColorWheelState {
    fn default() -> Self {
        Self {
            hue: 0.0,
            disabled: false,
            focused: false,
        }
    }
}

impl ColorWheelState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn width(&self, scale: Scale) -> f32 {
        match resolve(TokenName::ColorWheelWidth, Theme::Light, scale) {
            Some(TokenValue::Length(v)) => v,
            _ => 192.0,
        }
    }

    pub fn area_margin(&self, scale: Scale) -> f32 {
        match resolve(TokenName::ColorWheelColorAreaMargin, Theme::Light, scale) {
            Some(TokenValue::Length(v)) => v,
            _ => 12.0,
        }
    }

    pub fn focus_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        resolve_color_or(
            Some(TokenName::FocusIndicatorColor),
            theme,
            scale,
            [0.29, 0.46, 1.0, 1.0],
        )
    }

    pub fn role(&self) -> Role {
        Role::Slider
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum ColorWheelAction {
    SetHue(f32),
    SetFocused(bool),
    SetDisabled(bool),
}

pub struct ColorWheel;

impl Reducer for ColorWheel {
    type State = ColorWheelState;
    type Action = ColorWheelAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            ColorWheelAction::SetHue(h) => {
                if !state.disabled {
                    state.hue = h.rem_euclid(360.0);
                }
                Effect::none()
            }
            ColorWheelAction::SetFocused(f) => {
                state.focused = f;
                Effect::none()
            }
            ColorWheelAction::SetDisabled(d) => {
                state.disabled = d;
                Effect::none()
            }
        }
    }
}

use crate::view::{self, View};

/// 色相 (度) から不透明な RGBA を返す。彩度・明度は最大。
pub fn hue_color(hue: f32) -> [f32; 4] {
    let h = hue.rem_euclid(360.0) / 60.0;
    let x = 1.0 - (h % 2.0 - 1.0).abs();
    let (r, g, b) = match h as u32 {
        0 => (1.0, x, 0.0),
        1 => (x, 1.0, 0.0),
        2 => (0.0, 1.0, x),
        3 => (0.0, x, 1.0),
        4 => (x, 0.0, 1.0),
        _ => (1.0, 0.0, x),
    };
    [r, g, b, 1.0]
}

impl ColorWheelState {
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        const DOTS: usize = 120;
        let d = self.width(scale);
        let t = view::token_len("color-control-track-width", scale, 24.0);
        let r = (d - t) / 2.0;
        let turn = self.hue.rem_euclid(360.0) / 360.0;
        let handle = View::boxed()
            .size(t, t)
            .radius(t / 2.0)
            .fill(hue_color(self.hue))
            .border(3.0, view::white(theme, scale))
            .shadow([0.0, 0.0, 0.0, 0.4], [0.0, 0.0], 2.0, 0.0);
        let v = View::boxed()
            .size(d, d)
            .with_all(view::arc_dots(d, r, t, 0.0, 1.0, DOTS, |turn| {
                hue_color(turn * 360.0)
            }))
            .with(view::on_circle(d, r, turn, t, handle));
        if self.focused {
            v.border(2.0, self.focus_color(theme, scale))
        } else {
            v
        }
    }
}
