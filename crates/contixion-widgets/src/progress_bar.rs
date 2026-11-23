//! `ProgressBar` ウィジェット (SDD 準拠)。

use std::ops::{Deref, DerefMut};

use accesskit::Role;
use contixion_core::{Effect, Reducer};
pub use contixion_design_data::components::{
    ProgressBarLabelPosition, ProgressBarOptions, ProgressBarPart, ProgressBarSize,
    ProgressBarStaticColor,
};
use contixion_tokens::{Scale, Theme, token_by_name};

use crate::common::{Size, resolve_color_or, resolve_length_or};

impl From<Size> for ProgressBarSize {
    fn from(size: Size) -> Self {
        match size {
            Size::S => Self::S,
            Size::M => Self::M,
            Size::L => Self::L,
            Size::XL => Self::Xl,
        }
    }
}

impl From<ProgressBarSize> for Size {
    fn from(size: ProgressBarSize) -> Self {
        match size {
            ProgressBarSize::S => Self::S,
            ProgressBarSize::M => Self::M,
            ProgressBarSize::L => Self::L,
            ProgressBarSize::Xl => Self::XL,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ProgressBarState {
    pub options: ProgressBarOptions,
    pub value: Option<f32>,
    pub min: f32,
    pub max: f32,
    pub show_value_label: bool,
}

impl Default for ProgressBarState {
    fn default() -> Self {
        Self {
            options: ProgressBarOptions {
                value: Some(0.0),
                min_value: 0.0,
                max_value: 1.0,
                size: ProgressBarSize::M,
                label: None,
                hide_label: false,
                is_indeterminate: false,
                label_position: ProgressBarLabelPosition::Top,
                static_color: None,
                value_label: None,
                width: None,
            },
            value: Some(0.0),
            min: 0.0,
            max: 1.0,
            show_value_label: false,
        }
    }
}

impl Deref for ProgressBarState {
    type Target = ProgressBarOptions;

    fn deref(&self) -> &Self::Target {
        &self.options
    }
}

impl DerefMut for ProgressBarState {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.options
    }
}

impl ProgressBarState {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub const fn with_value(mut self, value: f32) -> Self {
        let clamped = value.clamp(self.min, self.max);
        self.value = Some(clamped);
        self.options.value = Some(clamped as f64);
        self.options.is_indeterminate = false;
        self
    }

    #[must_use]
    pub fn with_size(mut self, size: impl Into<ProgressBarSize>) -> Self {
        self.options.size = size.into();
        self
    }

    #[must_use]
    pub fn with_label(mut self, label: impl Into<String>) -> Self {
        self.options.label = Some(label.into());
        self
    }

    #[must_use]
    pub const fn with_static_color(mut self, static_color: ProgressBarStaticColor) -> Self {
        self.options.static_color = Some(static_color);
        self
    }

    #[must_use]
    pub fn indeterminate() -> Self {
        Self {
            value: None,
            options: ProgressBarOptions {
                value: None,
                is_indeterminate: true,
                ..ProgressBarOptions::default()
            },
            ..Self::default()
        }
    }

    #[must_use]
    pub const fn is_indeterminate(&self) -> bool {
        self.options.is_indeterminate || self.value.is_none()
    }

    #[must_use]
    pub fn progress_ratio(&self) -> f32 {
        self.value.map_or(0.0, |v| {
            if (self.max - self.min).abs() < f32::EPSILON {
                0.0
            } else {
                ((v - self.min) / (self.max - self.min)).clamp(0.0, 1.0)
            }
        })
    }

    #[must_use]
    pub fn thickness(&self, scale: Scale) -> f32 {
        let token = match self.options.size {
            ProgressBarSize::S => token_by_name("progress-bar-thickness-small"),
            ProgressBarSize::M => token_by_name("progress-bar-thickness-medium"),
            ProgressBarSize::L => token_by_name("progress-bar-thickness-large"),
            ProgressBarSize::Xl => token_by_name("progress-bar-thickness-extra-large"),
        };
        resolve_length_or(token, Theme::Light, scale, 4.0)
    }

    #[must_use]
    pub fn min_width(&self, scale: Scale) -> f32 {
        resolve_length_or(
            token_by_name("progress-bar-minimum-width"),
            Theme::Light,
            scale,
            48.0,
        )
    }

    #[must_use]
    pub fn max_width(&self, scale: Scale) -> f32 {
        resolve_length_or(
            token_by_name("progress-bar-maximum-width"),
            Theme::Light,
            scale,
            768.0,
        )
    }

    #[must_use]
    pub(crate) fn track_color(theme: Theme, scale: Scale) -> [f32; 4] {
        resolve_color_or(
            token_by_name("gray-300"),
            theme,
            scale,
            [0.8, 0.8, 0.8, 1.0],
        )
    }

    #[must_use]
    pub(crate) fn fill_color(theme: Theme, scale: Scale) -> [f32; 4] {
        resolve_color_or(
            token_by_name("accent-background-color-default"),
            theme,
            scale,
            [0.15, 0.45, 0.9, 1.0],
        )
    }

    #[must_use]
    pub const fn accesskit_role(&self) -> Role {
        Role::ProgressIndicator
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum ProgressBarAction {
    SetValue(Option<f32>),
}

#[derive(Debug, Default, Clone, Copy)]
pub struct ProgressBar;

impl Reducer for ProgressBar {
    type State = ProgressBarState;
    type Action = ProgressBarAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            ProgressBarAction::SetValue(val) => {
                let clamped = val.map(|v| v.clamp(state.min, state.max));
                state.value = clamped;
                state.options.value = clamped.map(f64::from);
                state.options.is_indeterminate = clamped.is_none();
            }
        }
        Effect::none()
    }
}

use crate::view::{self, View};

impl ProgressBarState {
    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let w = 192.0_f32.clamp(
            self.min_width(scale),
            self.max_width(scale).max(self.min_width(scale)),
        );
        let t = self.thickness(scale);
        let ratio = if self.is_indeterminate() {
            0.4
        } else {
            self.progress_ratio()
        };
        let fs = view::font(Size::from(self.options.size), scale);
        let fg = view::content_color(theme, scale, false);
        let mut v = View::column()
            .target(ProgressBarPart::Track as u32)
            .width(w)
            .gap(4.0)
            .stretch();
        if self.options.label.is_some() || self.show_value_label {
            let mut head = View::row().between().align_center();
            if let Some(label) = &self.options.label {
                head = head.with(
                    View::text(label.clone(), fs, 400.0, fg).target(ProgressBarPart::Label as u32),
                );
            }
            if self.show_value_label && !self.is_indeterminate() {
                head = head.with(
                    View::text(format!("{:.0}%", ratio * 100.0), fs, 400.0, fg)
                        .target(ProgressBarPart::Value as u32),
                );
            }
            v = v.with(head);
        }
        v.with(view::bar(
            w * ratio,
            t,
            Self::track_color(theme, scale),
            Self::fill_color(theme, scale),
        ))
    }
}
