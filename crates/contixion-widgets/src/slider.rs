//! Slider ウィジェット (SDD `slider` 準拠)。
//!
//! 値は `options.value` (未設定は `min_value`)。寸法関数は `RangeSlider` と共有し、`Size` を受け取る。

use contixion_design_data::components::{
    SliderHandleStyle, SliderLabelPosition, SliderOrientation, SliderTrackStyle,
};
use std::ops::{Deref, DerefMut};

use crate::tokens::{Scale, Theme, TokenName, token_by_name};
use accesskit::Role;
use contixion_core::{Effect, Reducer};
pub use contixion_design_data::components::{SliderOptions, SliderSize};

use crate::common::{Size, resolve_color_or, resolve_length_or};
use crate::num::f64_f32;
use crate::view::{self, SliderTrack, View};

#[derive(Debug, Clone, PartialEq, Default)]
pub struct SliderState {
    pub options: SliderOptions,
    pub hovered: bool,
    pub focused: bool,
    pub active: bool,
    /// 見出しを持たず軌道だけを描く場合の幅。
    pub bare_width: Option<f32>,
}

impl Deref for SliderState {
    type Target = SliderOptions;

    fn deref(&self) -> &Self::Target {
        &self.options
    }
}

impl DerefMut for SliderState {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.options
    }
}

/// 軌道の幅 (論理 px)。
pub const TRACK_WIDTH: f32 = 192.0;

/// 大きさ `size` のつまみの直径。
pub fn handle_size(size: Size, scale: Scale) -> f32 {
    let (token, fallback) = match size {
        Size::S => (TokenName::SliderHandleSizeSmall, 14.0),
        Size::M => (TokenName::SliderHandleSizeMedium, 16.0),
        Size::L => (TokenName::SliderHandleSizeLarge, 18.0),
        Size::XL => (TokenName::SliderHandleSizeExtraLarge, 20.0),
    };
    resolve_length_or(Some(token), Theme::Light, scale, fallback)
}

/// 大きさ `size` の操作部の高さ。
pub fn control_height(size: Size, scale: Scale) -> f32 {
    let (token, fallback) = match size {
        Size::S => (TokenName::SliderControlHeightSmall, 14.0),
        Size::M => (TokenName::SliderControlHeightMedium, 16.0),
        Size::L => (TokenName::SliderControlHeightLarge, 18.0),
        Size::XL => (TokenName::SliderControlHeightExtraLarge, 20.0),
    };
    resolve_length_or(Some(token), Theme::Light, scale, fallback)
}

pub fn label_color(disabled: bool, theme: Theme, scale: Scale) -> [f32; 4] {
    if disabled {
        resolve_color_or(
            Some(TokenName::DisabledContentColor),
            theme,
            scale,
            [0.55, 0.55, 0.55, 1.0],
        )
    } else {
        resolve_color_or(
            Some(TokenName::NeutralContentColorDefault),
            theme,
            scale,
            [0.15, 0.15, 0.15, 1.0],
        )
    }
}

/// `value` の `min..=max` 内の位置 (0.0..=1.0)。幅が 0 以下なら 0.0。
pub const fn ratio(value: f64, min: f64, max: f64) -> f32 {
    let span = max - min;
    if span > 0.0 {
        f64_f32(((value - min) / span).clamp(0.0, 1.0))
    } else {
        0.0
    }
}

/// Slider と `RangeSlider` が共有する軌道の寸法と配色。
pub fn track(size: Size, disabled: bool, theme: Theme, scale: Scale) -> SliderTrack {
    let handle = handle_size(size, scale);
    let rail = view::gray(300, theme, scale);
    SliderTrack {
        width: TRACK_WIDTH,
        height: control_height(size, scale).max(handle),
        handle,
        thickness: resolve_length_or(
            token_by_name("slider-track-thickness"),
            Theme::Light,
            scale,
            4.0,
        ),
        rail,
        accent: if disabled {
            rail
        } else {
            view::accent_color(theme, scale)
        },
        knob: view::gray(50, theme, scale),
        hover: view::token_color("accent-background-color-hover", theme, scale),
        down: view::token_color("accent-background-color-down", theme, scale),
        focus: view::token_color("focus-indicator-color", theme, scale),
        down_width: down_border_width(size, scale),
        gap: resolve_length_or(Some(TokenName::SliderHandleGap), Theme::Light, scale, 4.0),
    }
}

/// 押下中のつまみの枠幅。
fn down_border_width(size: Size, scale: Scale) -> f32 {
    let (token, fallback) = match size {
        Size::S => (TokenName::SliderHandleBorderWidthDownSmall, 5.0),
        Size::M => (TokenName::SliderHandleBorderWidthDownMedium, 6.0),
        Size::L => (TokenName::SliderHandleBorderWidthDownLarge, 7.0),
        Size::XL => (TokenName::SliderHandleBorderWidthDownExtraLarge, 8.0),
    };
    resolve_length_or(Some(token), Theme::Light, scale, fallback)
}

/// 見出し行 (`label` と `value`) の下に `control` を縦に並べる。
pub fn labeled(
    size: Size,
    disabled: bool,
    (label, value): (&str, String),
    theme: Theme,
    scale: Scale,
    control: View,
) -> View {
    let fs = view::font(size, scale);
    let fg = label_color(disabled, theme, scale);
    let head = View::row()
        .between()
        .align_center()
        .with(View::text(label, fs, 400.0, fg))
        .with(View::text(value, fs, 400.0, fg));
    View::column()
        .width(TRACK_WIDTH)
        .gap(4.0)
        .stretch()
        .with(head)
        .with(control)
}

impl SliderState {
    #[must_use]
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            options: SliderOptions {
                label: Some(label.into()),
                ..SliderOptions::default()
            },
            ..Self::default()
        }
    }

    #[must_use]
    pub fn with_options(mut self, options: SliderOptions) -> Self {
        self.options = options;
        self
    }

    #[must_use]
    pub fn with_label(mut self, label: impl Into<String>) -> Self {
        self.options.label = Some(label.into());
        self
    }

    #[must_use]
    pub fn with_value(mut self, value: f64) -> Self {
        let (min, max) = (self.options.min_value, self.options.max_value);
        self.options.value = Some(if min <= max {
            value.clamp(min, max)
        } else {
            value
        });
        self
    }

    #[must_use]
    pub const fn with_min_value(mut self, min_value: f64) -> Self {
        self.options.min_value = min_value;
        self
    }

    #[must_use]
    pub const fn with_max_value(mut self, max_value: f64) -> Self {
        self.options.max_value = max_value;
        self
    }

    #[must_use]
    pub const fn with_step(mut self, step: f64) -> Self {
        self.options.step = step;
        self
    }

    #[must_use]
    pub const fn with_fill_start(mut self, fill_start: f64) -> Self {
        self.options.fill_start = fill_start;
        self
    }

    #[must_use]
    pub const fn with_fill(mut self, fill: bool) -> Self {
        self.options.has_fill = fill;
        self
    }

    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.options.is_disabled = disabled;
        self
    }

    #[must_use]
    pub const fn with_editable(mut self, editable: bool) -> Self {
        self.options.is_editable = editable;
        self
    }

    #[must_use]
    pub const fn with_emphasized(mut self, emphasized: bool) -> Self {
        self.options.is_emphasized = emphasized;
        self
    }

    #[must_use]
    pub const fn with_range(mut self, range: bool) -> Self {
        self.options.is_range = range;
        self
    }

    #[must_use]
    pub const fn with_handle_style(mut self, style: SliderHandleStyle) -> Self {
        self.options.handle_style = style;
        self
    }

    #[must_use]
    pub const fn with_track_style(mut self, style: SliderTrackStyle) -> Self {
        self.options.track_style = style;
        self
    }

    #[must_use]
    pub const fn with_label_position(mut self, position: SliderLabelPosition) -> Self {
        self.options.label_position = position;
        self
    }

    #[must_use]
    pub const fn with_orientation(mut self, orientation: SliderOrientation) -> Self {
        self.options.orientation = orientation;
        self
    }

    #[must_use]
    pub fn with_size(mut self, size: impl Into<SliderSize>) -> Self {
        self.options.size = size.into();
        self
    }

    #[must_use]
    pub fn with_value_format(mut self, format: impl Into<String>) -> Self {
        self.options.value_format = Some(format.into());
        self
    }

    #[must_use]
    pub const fn with_width(mut self, width: f64) -> Self {
        self.options.width = Some(width);
        self
    }

    #[must_use]
    pub fn label(&self) -> &str {
        self.options.label.as_deref().unwrap_or("")
    }

    /// 現在値。未設定は `min_value`。
    #[must_use]
    pub fn value(&self) -> f64 {
        self.options.value.unwrap_or(self.options.min_value)
    }

    fn size_step(&self) -> Size {
        Size::from(self.options.size)
    }

    #[must_use]
    pub fn handle_size(&self, scale: Scale) -> f32 {
        handle_size(self.size_step(), scale)
    }

    #[must_use]
    pub fn control_height(&self, scale: Scale) -> f32 {
        control_height(self.size_step(), scale)
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::Slider
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum SliderAction {
    SetValue(f64),
    StepUp,
    StepDown,
    SetHovered(bool),
    SetFocused(bool),
    SetActive(bool),
    SetDisabled(bool),
}

#[derive(Debug, Default, Clone, Copy)]
pub struct Slider;

contixion_widgets_core::impl_interactive!(SliderState, Slider, SliderAction {
    set_hovered => SetHovered,
    set_active => SetActive,
    set_focused => SetFocused,
});

impl Reducer for Slider {
    type State = SliderState;
    type Action = SliderAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        if state.is_disabled && !matches!(action, SliderAction::SetDisabled(_)) {
            return Effect::none();
        }
        let options = &mut state.options;
        let (min, max, step) = (options.min_value, options.max_value, options.step);
        let current = options.value.unwrap_or(min);
        match action {
            SliderAction::SetValue(val) => options.value = Some(val.clamp(min, max)),
            SliderAction::StepUp => options.value = Some((current + step).clamp(min, max)),
            SliderAction::StepDown => options.value = Some((current - step).clamp(min, max)),
            SliderAction::SetHovered(h) => state.hovered = h,
            SliderAction::SetFocused(f) => state.focused = f,
            SliderAction::SetActive(active) => state.active = active,
            SliderAction::SetDisabled(d) => options.is_disabled = d,
        }
        Effect::none()
    }
}

impl SliderState {
    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let step = self.size_step();
        let track = track(step, self.is_disabled, theme, scale);
        let value = self.value();
        let at = ratio(value, self.min_value, self.max_value);
        let state = view::Interaction {
            hovered: self.hovered,
            focused: self.focused,
            active: self.active,
        }
        .when(!self.is_disabled);
        if let Some(width) = self.bare_width {
            let track = SliderTrack { width, ..track };
            return view::slider_track(&track, [0.0, track.center_x(at)], &[(at, state)]);
        }
        let control = view::slider_track(&track, [0.0, track.center_x(at)], &[(at, state)]);
        labeled(
            step,
            self.is_disabled,
            (self.label(), value.to_string()),
            theme,
            scale,
            control,
        )
    }
}
