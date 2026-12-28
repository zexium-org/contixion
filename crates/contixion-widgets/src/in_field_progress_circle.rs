//! `InFieldProgressCircleState` (SDD `in-field-progress-circle` 準拠)。欄の内側に置く小さな進捗円。
//!
//! 軌道はグレー、進捗はアクセント色の点列。`value` が `None` は不確定で、四分円を描く。
//!
//! 径は `in-field-progress-circle-size-*`、太さは `progress-circle-thickness-small` (SDD の関係表は全段階で共通)、
//! 軌道色は `gray-300`、進捗色は `accent-content-color-default`。

use std::time::Duration;

use accesskit::Role;
use contixion_design_data::components::InFieldProgressCirclePart;
use contixion_widgets_core::MotionPreference;

use crate::common::{Size, color_of, length_of};
use crate::tokens::{Scale, Theme, TokenName};
use crate::view::{self, View};

const DOT_COUNT: usize = 12;
const INDETERMINATE_SWEEP: f32 = 0.25;

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct InFieldProgressCircleState {
    size: Size,
    value: Option<f32>,
    /// 不確定表示の回転位相 (周回 `0.0..1.0`)。`tick` が進める。
    phase: f32,
    preference: MotionPreference,
}

impl InFieldProgressCircleState {
    #[must_use]
    pub const fn new(size: Size) -> Self {
        Self {
            size,
            value: None,
            phase: 0.0,
            preference: MotionPreference::Full,
        }
    }

    /// `0.0..=1.0` へ丸める。
    #[must_use]
    pub const fn with_value(mut self, value: f32) -> Self {
        self.value = Some(value.clamp(0.0, 1.0));
        self
    }

    /// モーション設定を与える。[`MotionPreference::Reduced`] では位相を止める。
    #[must_use]
    pub fn with_motion_preference(mut self, preference: MotionPreference) -> Self {
        self.preference = preference;
        if preference.is_reduced() {
            self.phase = 0.0;
        }
        self
    }

    /// 不確定表示の回転位相 (周回)。
    #[must_use]
    pub const fn phase(&self) -> f32 {
        self.phase
    }

    /// 起動からの経過 `since_start` で位相を進める。確定値では何もしない。
    pub fn tick(&mut self, since_start: Duration) {
        if self.value.is_none() {
            self.phase = self.preference.loading_phase(since_start);
        }
    }

    /// 再描画周期が要るか (不確定で回転中)。
    #[must_use]
    pub const fn animating(&self) -> bool {
        self.value.is_none() && !self.preference.is_reduced()
    }

    #[must_use]
    pub fn diameter(&self, scale: Scale) -> f32 {
        length_of(
            self.size.pick([
                TokenName::InFieldProgressCircleSize75,
                TokenName::InFieldProgressCircleSize100,
                TokenName::InFieldProgressCircleSize200,
                TokenName::InFieldProgressCircleSize300,
            ]),
            scale,
        )
    }

    #[must_use]
    pub fn thickness(&self, scale: Scale) -> f32 {
        length_of(TokenName::ProgressCircleThicknessSmall, scale)
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::ProgressIndicator
    }

    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let (diameter, thickness) = (self.diameter(scale), self.thickness(scale));
        let fill = color_of(TokenName::AccentContentColorDefault, theme, scale);
        View::boxed()
            .size(diameter, diameter)
            .radius(diameter / 2.0)
            .target(InFieldProgressCirclePart::Track as u32)
            .with(view::ring(
                diameter,
                thickness,
                color_of(TokenName::Gray300, theme, scale),
            ))
            .with_all(view::arc_dots(
                diameter,
                (diameter - thickness) / 2.0,
                thickness,
                if self.value.is_none() {
                    self.phase
                } else {
                    0.0
                },
                self.value.unwrap_or(INDETERMINATE_SWEEP),
                DOT_COUNT,
                |_| fill,
            ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn indeterminate_phase_rotates_and_reduced_freezes() {
        let mut state = InFieldProgressCircleState::default();
        assert!(state.animating());
        state.tick(Duration::from_millis(500));
        assert!((state.phase() - 0.5).abs() < 1e-6);

        let mut reduced =
            InFieldProgressCircleState::default().with_motion_preference(MotionPreference::Reduced);
        assert!(!reduced.animating());
        reduced.tick(Duration::from_millis(500));
        assert_eq!(reduced.phase(), 0.0);

        let mut determinate = InFieldProgressCircleState::default().with_value(0.5);
        assert!(!determinate.animating());
        determinate.tick(Duration::from_millis(500));
        assert_eq!(determinate.phase(), 0.0);
    }
}
