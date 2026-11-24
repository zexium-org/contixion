//! `ProgressCircle` ウィジェット (SDD 準拠)。

use std::ops::{Deref, DerefMut};

use crate::tokens::{Scale, Theme, token_by_name};
use accesskit::Role;
use contixion_core::{Effect, Reducer};
pub use contixion_design_data::components::{
    ProgressCircleOptions, ProgressCirclePart, ProgressCircleSize, ProgressCircleStaticColor,
};

use crate::common::{Size, resolve_color_or, resolve_length_or};
use crate::num::{f32_usize, range_ratio};

impl From<Size> for ProgressCircleSize {
    fn from(size: Size) -> Self {
        match size {
            Size::S => Self::S,
            Size::M => Self::M,
            Size::L | Size::XL => Self::L,
        }
    }
}

impl From<ProgressCircleSize> for Size {
    fn from(size: ProgressCircleSize) -> Self {
        match size {
            ProgressCircleSize::S => Self::S,
            ProgressCircleSize::M => Self::M,
            ProgressCircleSize::L => Self::L,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ProgressCircleState {
    pub options: ProgressCircleOptions,
    pub over_background: bool,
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
    pub const fn with_value(mut self, value: f64) -> Self {
        self.options.value = Some(value.clamp(self.options.min_value, self.options.max_value));
        self.options.is_indeterminate = false;
        self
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
        let sweep = self.options.value.map_or(0.25, |value| {
            range_ratio(value, self.options.min_value, self.options.max_value)
        });
        let fill = self.fill_color(theme, scale);
        let count = f32_usize(
            ((std::f32::consts::TAU * r * sweep) / (t * 0.4))
                .ceil()
                .max(1.0),
        );
        View::boxed()
            .target(ProgressCirclePart::Track as u32)
            .size(d, d)
            .with(view::ring(d, t, self.track_color(theme, scale)))
            .with_all(view::arc_dots(d, r, t, 0.0, sweep, count, |_| fill))
    }
}
