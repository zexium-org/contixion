//! `ProgressCircle` ウィジェット (SDD 準拠)。

use std::ops::{Deref, DerefMut};
use std::time::Duration;

use contixion_widgets_core::{Easing, MotionPreference, MotionRole, Tween};

use crate::tokens::{Scale, Theme, token_by_name};
use accesskit::Role;
use contixion_core::{Effect, Reducer};
pub use contixion_design_data::components::{
    ProgressCircleOptions, ProgressCirclePart, ProgressCircleSize, ProgressCircleStaticColor,
};

use crate::common::{resolve_color_or, resolve_length_or};
use crate::num::{f32_usize, range_ratio};

#[derive(Debug, Clone, PartialEq)]
pub struct ProgressCircleState {
    pub options: ProgressCircleOptions,
    pub over_background: bool,
    /// 不確定表示の回転位相 (周回 `0.0..1.0`)。`tick` が進める。
    phase: f32,
    /// 表示中の進捗率。値の変化を補間する。
    displayed: Tween<f32>,
    preference: MotionPreference,
}

/// 値域の既定は `0..1` (SDD の `0..100` を上書きする)。
impl Default for ProgressCircleState {
    fn default() -> Self {
        Self {
            options: ProgressCircleOptions {
                value: Some(0.0),
                max_value: 1.0,
                ..ProgressCircleOptions::default()
            },
            over_background: false,
            phase: 0.0,
            displayed: Tween::new(0.0, 0.0, Duration::ZERO, Easing::Standard),
            preference: MotionPreference::Full,
        }
    }
}

impl Deref for ProgressCircleState {
    type Target = ProgressCircleOptions;

    fn deref(&self) -> &Self::Target {
        &self.options
    }
}

impl DerefMut for ProgressCircleState {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.options
    }
}

impl ProgressCircleState {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn with_value(mut self, value: f64) -> Self {
        self.options.value = Some(value.clamp(self.options.min_value, self.options.max_value));
        self.options.is_indeterminate = false;
        let ratio = self.ratio();
        self.displayed = Tween::new(ratio, ratio, Duration::ZERO, Easing::Standard);
        self
    }

    /// モーション設定を与える。[`MotionPreference::Reduced`] では表示値を即時値へ寄せ、位相を止める。
    #[must_use]
    pub fn with_motion_preference(mut self, preference: MotionPreference) -> Self {
        self.set_motion_preference(preference);
        self
    }

    pub fn set_motion_preference(&mut self, preference: MotionPreference) {
        self.preference = preference;
        if preference.is_reduced() {
            self.phase = 0.0;
            let ratio = self.ratio();
            self.displayed = Tween::new(ratio, ratio, Duration::ZERO, Easing::Standard);
        }
    }

    #[must_use]
    pub const fn motion_preference(&self) -> MotionPreference {
        self.preference
    }

    /// 現在の値の進捗率 `0.0..=1.0`。不確定では四分円の `0.25`。
    #[must_use]
    pub fn ratio(&self) -> f32 {
        self.options.value.map_or(0.25, |value| {
            range_ratio(value, self.options.min_value, self.options.max_value)
        })
    }

    /// 補間中の表示進捗率。
    #[must_use]
    pub fn displayed_ratio(&self) -> f32 {
        self.displayed.value()
    }

    /// 不確定表示の回転位相 (周回)。
    #[must_use]
    pub const fn phase(&self) -> f32 {
        self.phase
    }

    /// 時間を進める。`dt` は前フレームからの経過、`since_start` は起動からの経過。
    /// 不確定では位相を回し、確定では表示値を目標へ寄せる。
    pub fn tick(&mut self, dt: Duration, since_start: Duration) {
        self.displayed.advance(dt);
        if self.is_indeterminate() {
            self.phase = self.preference.loading_phase(since_start);
        }
    }

    /// 再描画周期が要るか (回転中、または値の補間中)。
    #[must_use]
    pub fn animating(&self) -> bool {
        (self.is_indeterminate() && !self.preference.is_reduced()) || self.displayed.is_running()
    }

    #[must_use]
    pub fn indeterminate() -> Self {
        let mut state = Self::default();
        state.options.value = None;
        state.options.is_indeterminate = true;
        state
    }

    #[must_use]
    pub const fn is_indeterminate(&self) -> bool {
        self.options.is_indeterminate || self.options.value.is_none()
    }

    #[must_use]
    pub fn with_size(mut self, size: impl Into<ProgressCircleSize>) -> Self {
        self.options.size = size.into();
        self
    }

    #[must_use]
    pub const fn with_static_color(mut self, static_color: ProgressCircleStaticColor) -> Self {
        self.options.static_color = Some(static_color);
        self
    }

    #[must_use]
    pub(crate) fn diameter(&self, scale: Scale) -> f32 {
        let token = match self.options.size {
            ProgressCircleSize::S => token_by_name("progress-circle-size-small"),
            ProgressCircleSize::M => token_by_name("progress-circle-size-medium"),
            ProgressCircleSize::L => token_by_name("progress-circle-size-large"),
        };
        resolve_length_or(token, Theme::Light, scale, 32.0)
    }

    #[must_use]
    pub fn thickness(&self, scale: Scale) -> f32 {
        let token = match self.options.size {
            ProgressCircleSize::S => token_by_name("progress-circle-thickness-small"),
            ProgressCircleSize::M => token_by_name("progress-circle-thickness-medium"),
            ProgressCircleSize::L => token_by_name("progress-circle-thickness-large"),
        };
        resolve_length_or(token, Theme::Light, scale, 3.0)
    }

    #[must_use]
    pub(crate) fn track_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        if let Some(static_color) = self.options.static_color {
            return match static_color {
                ProgressCircleStaticColor::White => [1.0, 1.0, 1.0, 0.3],
                ProgressCircleStaticColor::Black => [0.0, 0.0, 0.0, 0.3],
            };
        }

        if self.over_background {
            resolve_color_or(
                token_by_name("transparent-white-300"),
                theme,
                scale,
                [1.0, 1.0, 1.0, 0.3],
            )
        } else {
            resolve_color_or(
                token_by_name("gray-300"),
                theme,
                scale,
                [0.8, 0.8, 0.8, 1.0],
            )
        }
    }

    #[must_use]
    pub(crate) fn fill_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        if let Some(static_color) = self.options.static_color {
            return match static_color {
                ProgressCircleStaticColor::White => [1.0, 1.0, 1.0, 1.0],
                ProgressCircleStaticColor::Black => [0.0, 0.0, 0.0, 1.0],
            };
        }

        if self.over_background {
            resolve_color_or(
                token_by_name("transparent-white-900"),
                theme,
                scale,
                [1.0, 1.0, 1.0, 0.9],
            )
        } else {
            resolve_color_or(
                token_by_name("accent-content-color-default"),
                theme,
                scale,
                [0.15, 0.45, 0.9, 1.0],
            )
        }
    }

    #[must_use]
    pub const fn accesskit_role(&self) -> Role {
        Role::ProgressIndicator
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum ProgressCircleAction {
    SetValue(Option<f64>),
}

#[derive(Debug, Default, Clone, Copy)]
pub struct ProgressCircle;

impl Reducer for ProgressCircle {
    type State = ProgressCircleState;
    type Action = ProgressCircleAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            ProgressCircleAction::SetValue(val) => {
                let options = &mut state.options;
                options.value = val.map(|v| v.clamp(options.min_value, options.max_value));
                options.is_indeterminate = options.value.is_none();
                let ratio = state.ratio();
                state.displayed.retarget_with_preference(
                    ratio,
                    MotionRole::Transition.duration(),
                    state.preference,
                );
            }
        }
        Effect::none()
    }
}

use crate::view::{self, View};

impl ProgressCircleState {
    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let d = self.diameter(scale);
        let t = self.thickness(scale);
        let r = (d - t) / 2.0;
        let sweep = if self.is_indeterminate() {
            0.25
        } else {
            self.displayed_ratio()
        };
        let from = if self.is_indeterminate() {
            self.phase
        } else {
            0.0
        };
        let fill = self.fill_color(theme, scale);
        let count = f32_usize(
            ((std::f32::consts::TAU * r * sweep) / (t * 0.4))
                .ceil()
                .max(1.0),
        );
        View::boxed()
            .target(ProgressCirclePart::Track as u32)
            .size(d, d)
            .radius(d / 2.0)
            .with(view::ring(d, t, self.track_color(theme, scale)))
            .with_all(view::arc_dots(d, r, t, from, sweep, count, |_| fill))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn indeterminate_phase_rotates_and_reduced_freezes() {
        let mut state = ProgressCircleState::indeterminate();
        assert!(state.animating());
        state.tick(Duration::from_millis(250), Duration::from_millis(250));
        assert!((state.phase() - 0.25).abs() < 1e-6);
        state.tick(Duration::from_millis(1000), Duration::from_millis(1250));
        assert!((state.phase() - 0.25).abs() < 1e-6, "1周期で戻る");

        let mut reduced =
            ProgressCircleState::indeterminate().with_motion_preference(MotionPreference::Reduced);
        assert!(!reduced.animating());
        reduced.tick(Duration::from_millis(250), Duration::from_millis(250));
        assert_eq!(reduced.phase(), 0.0);
    }

    #[test]
    fn value_change_tweens_displayed_ratio() {
        let mut state = ProgressCircleState::new().with_value(0.0);
        let mut reducer = ProgressCircle;
        reducer.reduce(&mut state, ProgressCircleAction::SetValue(Some(1.0)));
        assert_eq!(state.ratio(), 1.0);
        assert!(state.animating());
        state.tick(Duration::from_millis(100), Duration::from_millis(100));
        let mid = state.displayed_ratio();
        assert!(mid > 0.0 && mid < 1.0, "中間値 {mid}");
        state.tick(Duration::from_millis(100), Duration::from_millis(200));
        assert_eq!(state.displayed_ratio(), 1.0);
        assert!(!state.animating());
    }

    #[test]
    fn reduced_value_change_is_immediate() {
        let mut state = ProgressCircleState::new()
            .with_value(0.0)
            .with_motion_preference(MotionPreference::Reduced);
        let mut reducer = ProgressCircle;
        reducer.reduce(&mut state, ProgressCircleAction::SetValue(Some(0.8)));
        assert_eq!(state.displayed_ratio(), 0.8);
        assert!(!state.animating());
    }
}
