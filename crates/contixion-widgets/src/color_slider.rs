//! ColorSlider ウィジェット。

use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_tokens::{Scale, Theme, TokenName, TokenValue, resolve};

use crate::common::resolve_color_or;

#[derive(Debug, Clone, PartialEq)]
pub struct ColorSliderState {
    pub value: f32,
    pub vertical: bool,
    pub disabled: bool,
    pub focused: bool,
}

impl Default for ColorSliderState {
    fn default() -> Self {
        Self {
            value: 0.0,
            vertical: false,
            disabled: false,
            focused: false,
        }
    }
}

impl ColorSliderState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn track_width(&self, scale: Scale) -> f32 {
        match resolve(TokenName::ColorControlTrackWidth, Theme::Light, scale) {
            Some(TokenValue::Length(v)) => v,
            _ => 24.0,
        }
    }

    pub fn border_width(&self, scale: Scale) -> f32 {
        match resolve(TokenName::ColorSliderBorderWidth, Theme::Light, scale) {
            Some(TokenValue::Length(v)) => v,
            _ => 1.0,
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
pub enum ColorSliderAction {
    SetValue(f32),
    SetFocused(bool),
    SetDisabled(bool),
}

pub struct ColorSlider;

impl Reducer for ColorSlider {
    type State = ColorSliderState;
    type Action = ColorSliderAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            ColorSliderAction::SetValue(v) => {
                if !state.disabled {
                    state.value = v.clamp(0.0, 1.0);
                }
                Effect::none()
            }
            ColorSliderAction::SetFocused(f) => {
                state.focused = f;
                Effect::none()
            }
            ColorSliderAction::SetDisabled(d) => {
                state.disabled = d;
                Effect::none()
            }
        }
    }
}

use crate::view::{self, View};

impl ColorSliderState {
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        const LENGTH: f32 = 192.0;
        let t = self.track_width(scale);
        let segment = LENGTH / 6.0;
        let r = t / 2.0;
        let mut track = if self.vertical {
            View::boxed().size(t, LENGTH)
        } else {
            View::boxed().size(LENGTH, t)
        };
        for i in 0..6 {
            let from = crate::color_wheel::hue_color(i as f32 * 60.0);
            let to = crate::color_wheel::hue_color((i + 1) as f32 * 60.0);
            let (radii, angle, x, y, w, h) = match (self.vertical, i) {
                (false, 0) => ([r, 0.0, 0.0, r], 0.0, 0.0, 0.0, segment, t),
                (false, 5) => ([0.0, r, r, 0.0], 0.0, 5.0 * segment, 0.0, segment, t),
                (false, _) => ([0.0; 4], 0.0, i as f32 * segment, 0.0, segment, t),
                (true, 0) => (
                    [r, r, 0.0, 0.0],
                    std::f32::consts::FRAC_PI_2,
                    0.0,
                    0.0,
                    t,
                    segment,
                ),
                (true, 5) => (
                    [0.0, 0.0, r, r],
                    std::f32::consts::FRAC_PI_2,
                    0.0,
                    5.0 * segment,
                    t,
                    segment,
                ),
                (true, _) => (
                    [0.0; 4],
                    std::f32::consts::FRAC_PI_2,
                    0.0,
                    i as f32 * segment,
                    t,
                    segment,
                ),
            };
            track = track.with(
                View::boxed()
                    .size(w, h)
                    .at(x, y)
                    .radii(radii)
                    .gradient(from, to, angle),
            );
        }
        let along = self.value.clamp(0.0, 1.0) * (LENGTH - t);
        let handle = View::boxed()
            .size(t, t)
            .radius(r)
            .fill(crate::color_wheel::hue_color(
                self.value.clamp(0.0, 1.0) * 360.0,
            ))
            .border(3.0, view::white(theme, scale))
            .shadow([0.0, 0.0, 0.0, 0.4], [0.0, 0.0], 2.0, 0.0);
        let handle = if self.vertical {
            handle.at(0.0, along)
        } else {
            handle.at(along, 0.0)
        };
        let v = track.with(handle);
        if self.focused {
            v.border(2.0, self.focus_color(theme, scale))
        } else {
            v
        }
    }
}
