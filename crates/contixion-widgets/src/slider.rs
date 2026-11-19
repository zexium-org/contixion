//! Slider ウィジェット (SWC 準拠)。

use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_tokens::{Scale, Theme, TokenName, token_by_name};

use crate::common::{Size, resolve_color_or, resolve_length_or};
use crate::num::f64_f32;
use crate::view::{self, SliderTrack, View};

#[derive(Debug, Clone, PartialEq)]
pub struct SliderState {
    pub label: String,
    pub size: Size,
    pub value: f64,
    pub min: f64,
    pub max: f64,
    pub step: f64,
    pub disabled: bool,
    pub hovered: bool,
    pub focused: bool,
}

impl Default for SliderState {
    fn default() -> Self {
        Self {
            label: String::new(),
            size: Size::M,
            value: 0.0,
            min: 0.0,
            max: 100.0,
            step: 1.0,
            disabled: false,
            hovered: false,
            focused: false,
        }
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
    }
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
            label: label.into(),
            ..Self::default()
        }
    }

    #[must_use]
    pub fn handle_size(&self, scale: Scale) -> f32 {
        handle_size(self.size, scale)
    }

    #[must_use]
    pub fn control_height(&self, scale: Scale) -> f32 {
        control_height(self.size, scale)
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
    Hover(bool),
    Focus(bool),
    SetDisabled(bool),
}

#[derive(Debug, Default, Clone, Copy)]
pub struct Slider;

impl Reducer for Slider {
    type State = SliderState;
    type Action = SliderAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        if state.disabled {
            return Effect::none();
        }
        match action {
            SliderAction::SetValue(val) => {
                state.value = val.clamp(state.min, state.max);
            }
            SliderAction::StepUp => {
                state.value = (state.value + state.step).clamp(state.min, state.max);
            }
            SliderAction::StepDown => {
                state.value = (state.value - state.step).clamp(state.min, state.max);
            }
            SliderAction::Hover(h) => {
                state.hovered = h;
            }
            SliderAction::Focus(f) => {
                state.focused = f;
            }
            SliderAction::SetDisabled(d) => {
                state.disabled = d;
            }
        }
        Effect::none()
    }
}

impl SliderState {
    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let track = track(self.size, self.disabled, theme, scale);
        let at = ratio(self.value, self.min, self.max);
        let control = view::slider_track(&track, [0.0, track.center_x(at)], &[at]);
        labeled(
            self.size,
            self.disabled,
            (&self.label, self.value.to_string()),
            theme,
            scale,
            control,
        )
    }
}
