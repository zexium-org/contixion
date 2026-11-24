//! `ProgressBar` ウィジェット (SDD 準拠)。

use std::ops::{Deref, DerefMut};

use crate::tokens::{Scale, Theme, token_by_name};
use accesskit::Role;
use contixion_core::{Effect, Reducer};
pub use contixion_design_data::components::{
    ProgressBarOptions, ProgressBarPart, ProgressBarSize, ProgressBarStaticColor,
};

use crate::common::{Size, impl_size_conversions, resolve_color_or, resolve_length_or};
use crate::num::range_ratio;

impl_size_conversions!(ProgressBarSize);

#[derive(Debug, Clone, PartialEq)]
pub struct ProgressBarState {
    pub options: ProgressBarOptions,
    pub show_value_label: bool,
}

/// 値域の既定は `0..1` (SDD の `0..100` を上書きする)。
impl Default for ProgressBarState {
    fn default() -> Self {
        Self {
            options: ProgressBarOptions {
                value: Some(0.0),
                max_value: 1.0,
                ..ProgressBarOptions::default()
            },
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
    pub const fn with_value(mut self, value: f64) -> Self {
        self.options.value = Some(value.clamp(self.options.min_value, self.options.max_value));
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
    pub fn progress_ratio(&self) -> f32 {
        self.options.value.map_or(0.0, |value| {
            range_ratio(value, self.options.min_value, self.options.max_value)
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
    SetValue(Option<f64>),
}

#[derive(Debug, Default, Clone, Copy)]
pub struct ProgressBar;

impl Reducer for ProgressBar {
    type State = ProgressBarState;
    type Action = ProgressBarAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            ProgressBarAction::SetValue(val) => {
                let options = &mut state.options;
                options.value = val.map(|v| v.clamp(options.min_value, options.max_value));
                options.is_indeterminate = options.value.is_none();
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
