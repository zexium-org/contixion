//! `ProgressCircle` ウィジェット (SWC 準拠)。

use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_tokens::{Scale, Theme, token_by_name};

use crate::common::{Size, resolve_color_or, resolve_length_or};
use crate::num::f32_usize;

#[derive(Debug, Clone, PartialEq)]
pub struct ProgressCircleState {
    pub value: Option<f32>,
    pub size: Size,
    pub over_background: bool,
}

impl Default for ProgressCircleState {
    fn default() -> Self {
        Self {
            value: Some(0.0),
            size: Size::M,
            over_background: false,
        }
    }
}

impl ProgressCircleState {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub const fn with_value(mut self, value: f32) -> Self {
        self.value = Some(value.clamp(0.0, 1.0));
        self
    }

    #[must_use]
    pub fn indeterminate() -> Self {
        Self {
            value: None,
            ..Self::default()
        }
    }

    #[must_use]
    pub const fn is_indeterminate(&self) -> bool {
        self.value.is_none()
    }

    #[must_use]
    pub(crate) fn diameter(&self, scale: Scale) -> f32 {
        let token = match self.size {
            Size::S => token_by_name("progress-circle-size-small"),
            Size::M => token_by_name("progress-circle-size-medium"),
            Size::L | Size::XL => token_by_name("progress-circle-size-large"),
        };
        resolve_length_or(token, Theme::Light, scale, 32.0)
    }

    #[must_use]
    pub fn thickness(&self, scale: Scale) -> f32 {
        let token = match self.size {
            Size::S => token_by_name("progress-circle-thickness-small"),
            Size::M => token_by_name("progress-circle-thickness-medium"),
            Size::L | Size::XL => token_by_name("progress-circle-thickness-large"),
        };
        resolve_length_or(token, Theme::Light, scale, 3.0)
    }

    #[must_use]
    pub(crate) fn track_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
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
    SetValue(Option<f32>),
}

#[derive(Debug, Default, Clone, Copy)]
pub struct ProgressCircle;

impl Reducer for ProgressCircle {
    type State = ProgressCircleState;
    type Action = ProgressCircleAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            ProgressCircleAction::SetValue(val) => {
                state.value = val.map(|v| v.clamp(0.0, 1.0));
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
        let sweep = self.value.map_or(0.25, |v| v.clamp(0.0, 1.0));
        let fill = self.fill_color(theme, scale);
        let count = f32_usize(
            ((std::f32::consts::TAU * r * sweep) / (t * 0.4))
                .ceil()
                .max(1.0),
        );
        View::boxed()
            .size(d, d)
            .with(view::ring(d, t, self.track_color(theme, scale)))
            .with_all(view::arc_dots(d, r, t, 0.0, sweep, count, |_| fill))
    }
}
