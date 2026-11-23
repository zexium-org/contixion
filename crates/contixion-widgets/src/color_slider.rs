//! `ColorSlider` ウィジェット (SDD 準拠)。

use std::ops::{Deref, DerefMut};

use accesskit::Role;
use contixion_core::{Effect, Reducer};
#[allow(unused_imports)]
pub use contixion_design_data::components::{
    ColorSliderChannel, ColorSliderOptions, ColorSliderOrientation, ColorSliderPart,
    ColorSliderState as SddColorSliderState,
};
use contixion_tokens::{Scale, Theme, TokenName, TokenValue, resolve};

use crate::common::resolve_color_or;
use crate::num::usize_f32;
use crate::view::{self, View};

#[derive(Debug, Clone, PartialEq)]
pub struct ColorSliderState {
    pub options: ColorSliderOptions,
    pub value: f32,
    pub vertical: bool,
    pub disabled: bool,
    pub focused: bool,
}

impl Default for ColorSliderState {
    fn default() -> Self {
        Self {
            options: ColorSliderOptions::default(),
            value: 0.0,
            vertical: false,
            disabled: false,
            focused: false,
        }
    }
}

impl Deref for ColorSliderState {
    type Target = ColorSliderOptions;
    fn deref(&self) -> &Self::Target {
        &self.options
    }
}

impl DerefMut for ColorSliderState {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.options
    }
}

impl ColorSliderState {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn active_states(&self) -> Vec<SddColorSliderState> {
        let mut states = Vec::new();
        if self.focused {
            states.push(SddColorSliderState::KeyboardFocus);
        }
        states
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

    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        const LENGTH: f32 = 192.0;
        let is_vert =
            self.vertical || matches!(self.options.orientation, ColorSliderOrientation::Vertical);
        let thickness = self.track_width(scale);
        let segment = LENGTH / 6.0;
        let radius = thickness / 2.0;
        let mut track = if is_vert {
            View::boxed()
                .target(ColorSliderPart::Track as u32)
                .size(thickness, LENGTH)
        } else {
            View::boxed()
                .target(ColorSliderPart::Track as u32)
                .size(LENGTH, thickness)
        };
        for i in 0..6_usize {
            let from = crate::color_wheel::hue_color(usize_f32(i) * 60.0);
            let to = crate::color_wheel::hue_color(usize_f32(i + 1) * 60.0);
            let (radii, angle, x, y, width, height) = match (is_vert, i) {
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
                    .target(ColorSliderPart::Track as u32)
                    .size(width, height)
                    .at(x, y)
                    .radii(radii)
                    .gradient(from, to, angle),
            );
        }
        let along = self.value.clamp(0.0, 1.0) * (LENGTH - thickness);
        let handle = View::boxed()
            .target(ColorSliderPart::ColorHandle as u32)
            .size(thickness, thickness)
            .radius(radius)
            .fill(crate::color_wheel::hue_color(
                self.value.clamp(0.0, 1.0) * 360.0,
            ))
            .border(3.0, view::white(theme, scale))
            .shadow([0.0, 0.0, 0.0, 0.4], [0.0, 0.0], 2.0, 0.0);
        let handle = if is_vert {
            handle.at(0.0, along)
        } else {
            handle.at(along, 0.0)
        };
        let mut v = View::boxed()
            .target(ColorSliderPart::Container as u32)
            .with(track)
            .with(handle);
        if self.focused {
            let (w, h) = if is_vert {
                (thickness, LENGTH)
            } else {
                (LENGTH, thickness)
            };
            v = v.with(view::focus_ring(
                w,
                h,
                radius,
                Self::focus_color(theme, scale),
            ));
        }
        v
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
                if !state.disabled && !state.options.is_disabled {
                    state.value = v.clamp(0.0, 1.0);
                    state.options.value = Some(state.value as f64);
                }
            }
            ColorSliderAction::SetFocused(f) => {
                state.focused = f;
            }
            ColorSliderAction::SetDisabled(d) => {
                state.disabled = d;
                state.options.is_disabled = d;
            }
        }
        Effect::none()
    }
}
