//! `ColorSlider` ウィジェット (SDD 準拠)。

use std::ops::{Deref, DerefMut};

use crate::tokens::{Scale, Theme, TokenName, TokenValue, resolve};
use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_design_data::OptionError;
use contixion_design_data::components::{
    ColorSliderChannel, ColorSliderColorSpace, ColorSliderOptions, ColorSliderOrientation,
    ColorSliderPart, ColorSliderState as SddColorSliderState,
};

use crate::common::resolve_color_or;
use crate::num::{f64_f32, usize_f32};
use crate::view::{self, View};

const LENGTH: f32 = 192.0;

/// 色相 6 区間のグラデーション軌道。
fn gradient_track(is_vert: bool, thickness: f32) -> View {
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
    track
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct ColorSliderState {
    pub options: ColorSliderOptions,
    pub focused: bool,
    pub hovered: bool,
    pub active: bool,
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

    /// 制約 (`ColorSliderOptions::validate`) に違反する組合せを拒否して option を差し替える。
    /// 外部入力から組み立てる場合はこちらを使う。
    ///
    /// # Errors
    ///
    /// 組合せが制約に違反する場合は、その説明を返す (状態は作らない)。
    pub fn try_with_options(mut self, options: ColorSliderOptions) -> Result<Self, OptionError> {
        options.validate()?;
        self.options = options;
        Ok(self)
    }

    /// option を差し替える。制約違反は debug ビルドで `view` / `reduce` が検出する。
    #[must_use]
    pub fn with_options(mut self, options: ColorSliderOptions) -> Self {
        self.options = options;
        self
    }

    #[must_use]
    pub const fn with_channel(mut self, channel: ColorSliderChannel) -> Self {
        self.options.channel = channel;
        self
    }

    /// 色空間。`channel` がその色空間に無い組合せは制約違反になる。
    #[must_use]
    pub const fn with_color_space(mut self, color_space: Option<ColorSliderColorSpace>) -> Self {
        self.options.color_space = color_space;
        self
    }

    #[must_use]
    pub fn active_states(&self) -> Vec<SddColorSliderState> {
        let mut states = Vec::new();
        if self.focused {
            states.push(SddColorSliderState::KeyboardFocus);
        }
        states
    }

    /// `0.0..=1.0` に正規化した値。`options.value` を単一の保持先とする。
    #[must_use]
    pub fn value(&self) -> f32 {
        self.options.value.map_or(0.0, f64_f32).clamp(0.0, 1.0)
    }

    pub fn set_value(&mut self, value: f32) {
        self.options.value = Some(f64::from(value.clamp(0.0, 1.0)));
    }

    #[must_use]
    pub fn with_value(mut self, value: f32) -> Self {
        self.set_value(value);
        self
    }

    #[must_use]
    pub const fn is_vertical(&self) -> bool {
        matches!(self.options.orientation, ColorSliderOrientation::Vertical)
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
        debug_assert!(
            self.options.validate().is_ok(),
            "invalid ColorSliderOptions: {:?}",
            self.options.validate().err()
        );
        let is_vert = self.is_vertical();
        let thickness = self.track_width(scale);
        let radius = thickness / 2.0;
        let track = gradient_track(is_vert, thickness);
        let along = self.value() * (LENGTH - thickness);
        let handle = View::boxed()
            .target(ColorSliderPart::ColorHandle as u32)
            .size(thickness, thickness)
            .radius(radius)
            .fill(crate::color_wheel::hue_color(self.value() * 360.0))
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
    SetHovered(bool),
    SetActive(bool),
    SetDisabled(bool),
}

pub struct ColorSlider;

contixion_widgets_core::impl_interactive!(ColorSliderState, ColorSlider, ColorSliderAction {
    set_hovered => SetHovered,
    set_active => SetActive,
    set_focused => SetFocused,
});

impl Reducer for ColorSlider {
    type State = ColorSliderState;
    type Action = ColorSliderAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        debug_assert!(
            state.options.validate().is_ok(),
            "invalid ColorSliderOptions: {:?}",
            state.options.validate().err()
        );
        match action {
            ColorSliderAction::SetValue(v) => {
                if !state.options.is_disabled {
                    state.set_value(v);
                }
            }
            ColorSliderAction::SetFocused(f) => {
                state.focused = f;
            }
            ColorSliderAction::SetHovered(h) => {
                state.hovered = h && !state.options.is_disabled;
            }
            ColorSliderAction::SetActive(a) => {
                state.active = a && !state.options.is_disabled;
            }
            ColorSliderAction::SetDisabled(d) => {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn try_with_options_rejects_channel_outside_color_space() {
        // 既定の channel は blue (rgb)。hsl との組合せは制約違反。
        let mismatched = ColorSliderOptions {
            color_space: Some(ColorSliderColorSpace::Hsl),
            ..ColorSliderOptions::default()
        };
        assert!(
            ColorSliderState::new()
                .try_with_options(mismatched)
                .is_err()
        );
        let matched = ColorSliderState::new()
            .with_channel(ColorSliderChannel::Hue)
            .with_color_space(Some(ColorSliderColorSpace::Hsl));
        assert!(matched.options.validate().is_ok());
    }
}
