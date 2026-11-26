//! `InFieldProgressCircleState` (SDD `in-field-progress-circle` 準拠)。欄の内側に置く小さな進捗円。
//!
//! 軌道はグレー、進捗はアクセント色の点列。`value` が `None` は不確定で、四分円を描く。

use accesskit::Role;

use crate::common::Size;
use crate::tokens::{Scale, Theme};
use crate::view::{self, View};

const DOT_COUNT: usize = 12;
const INDETERMINATE_SWEEP: f32 = 0.25;

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct InFieldProgressCircleState {
    size: Size,
    value: Option<f32>,
}

impl InFieldProgressCircleState {
    #[must_use]
    pub const fn new(size: Size) -> Self {
        Self { size, value: None }
    }

    /// `0.0..=1.0` へ丸める。
    #[must_use]
    pub const fn with_value(mut self, value: f32) -> Self {
        self.value = Some(value.clamp(0.0, 1.0));
        self
    }

    #[must_use]
    pub fn diameter(&self) -> f32 {
        self.size.pick([16.0, 20.0, 24.0, 28.0])
    }

    #[must_use]
    pub fn thickness(&self) -> f32 {
        self.size.pick([2.0, 2.0, 3.0, 3.0])
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::ProgressIndicator
    }

    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let (diameter, thickness) = (self.diameter(), self.thickness());
        let fill = view::accent_color(theme, scale);
        View::boxed()
            .size(diameter, diameter)
            .radius(diameter / 2.0)
            .with(view::ring(
                diameter,
                thickness,
                view::gray(300, theme, scale),
            ))
            .with_all(view::arc_dots(
                diameter,
                (diameter - thickness) / 2.0,
                thickness,
                0.0,
                self.value.unwrap_or(INDETERMINATE_SWEEP),
                DOT_COUNT,
                |_| fill,
            ))
    }
}
