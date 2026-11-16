//! `ColorSlider` ウィジェット。

use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_tokens::{Scale, Theme, TokenName, TokenValue, resolve};

use crate::common::resolve_color_or;
use crate::num::usize_f32;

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
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn track_width(&self, scale: Scale) -> f32 {
        match resolve(TokenName::ColorControlTrackWidth, Theme::Light, scale) {
            Some(TokenValue::Length(v)) => v,
            _ => 24.0,
        }
    }

    #[must_use]
    pub fn border_width(&self, scale: Scale) -> f32 {
        match resolve(TokenName::ColorSliderBorderWidth, Theme::Light, scale) {
            Some(TokenValue::Length(v)) => v,
            _ => 1.0,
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
            }
            ColorSliderAction::SetFocused(f) => {
                state.focused = f;
            }
            ColorSliderAction::SetDisabled(d) => {
                state.disabled = d;
            }
        }
        Effect::none()
    }
}

use crate::view::{self, View};

impl ColorSliderState {
    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        const LENGTH: f32 = 192.0;
        let thickness = self.track_width(scale);
        let segment = LENGTH / 6.0;
        let radius = thickness / 2.0;
        let mut track = if self.vertical {
            View::boxed().size(thickness, LENGTH)
        } else {
            View::boxed().size(LENGTH, thickness)
        };
        for i in 0..6_usize {
            let from = crate::color_wheel::hue_color(usize_f32(i) * 60.0);
            let to = crate::color_wheel::hue_color(usize_f32(i + 1) * 60.0);
            let (radii, angle, x, y, width, height) = match (self.vertical, i) {
                (false, 0) => (
                    [radius, 0.0, 0.0, radius],
                    0.0,
                    0.0,
                    0.0,
                    segment,
                    thickness,
                ),
                (false, 5) => (
                    [0.0, radius, radius, 0.0],
                    0.0,
                    5.0 * segment,
                    0.0,
                    segment,
                    thickness,
                ),
                (false, _) => (
                    [0.0; 4],
                    0.0,
                    usize_f32(i) * segment,
                    0.0,
                    segment,
                    thickness,
                ),
                (true, 0) => (
                    [radius, radius, 0.0, 0.0],
                    std::f32::consts::FRAC_PI_2,
                    0.0,
                    0.0,
                    thickness,
                    segment,
                ),
                (true, 5) => (
                    [0.0, 0.0, radius, radius],
                    std::f32::consts::FRAC_PI_2,
                    0.0,
                    5.0 * segment,
                    thickness,
                    segment,
                ),
                (true, _) => (
                    [0.0; 4],
                    std::f32::consts::FRAC_PI_2,
                    0.0,
                    usize_f32(i) * segment,
                    thickness,
                    segment,
                ),
            };
            track = track.with(
                View::boxed()
                    .size(width, height)
                    .at(x, y)
                    .radii(radii)
                    .gradient(from, to, angle),
            );
        }
        let along = self.value.clamp(0.0, 1.0) * (LENGTH - thickness);
        let handle = View::boxed()
            .size(thickness, thickness)
            .radius(radius)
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
            let (w, h) = if self.vertical {
                (thickness, LENGTH)
            } else {
                (LENGTH, thickness)
            };
            v.with(view::focus_ring(
                w,
                h,
                radius,
                Self::focus_color(theme, scale),
            ))
        } else {
            v
        }
    }
}
