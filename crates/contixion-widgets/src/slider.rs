//! Slider ウィジェット (SWC 準拠)。

use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_tokens::{Scale, Theme, TokenName, token_by_name};

use crate::common::{Size, resolve_color_or, resolve_length_or};
use crate::num::f64_f32;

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
        let tok = match self.size {
            Size::S => TokenName::SliderHandleSizeSmall,
            Size::M => TokenName::SliderHandleSizeMedium,
            Size::L => TokenName::SliderHandleSizeLarge,
            Size::XL => TokenName::SliderHandleSizeExtraLarge,
        };
        resolve_length_or(
            Some(tok),
            Theme::Light,
            scale,
            match self.size {
                Size::S => 14.0,
                Size::M => 16.0,
                Size::L => 18.0,
                Size::XL => 20.0,
            },
        )
    }

    #[must_use]
    pub fn control_height(&self, scale: Scale) -> f32 {
        let tok = match self.size {
            Size::S => TokenName::SliderControlHeightSmall,
            Size::M => TokenName::SliderControlHeightMedium,
            Size::L => TokenName::SliderControlHeightLarge,
            Size::XL => TokenName::SliderControlHeightExtraLarge,
        };
        resolve_length_or(
            Some(tok),
            Theme::Light,
            scale,
            match self.size {
                Size::S => 14.0,
                Size::M => 16.0,
                Size::L => 18.0,
                Size::XL => 20.0,
            },
        )
    }

    #[must_use]
    pub(crate) fn label_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        if self.disabled {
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

use crate::view::{self, View};

impl SliderState {
    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        const WIDTH: f32 = 192.0;
        let hs = self.handle_size(scale);
        let ch = self.control_height(scale).max(hs);
        let t = resolve_length_or(
            token_by_name("slider-track-thickness"),
            Theme::Light,
            scale,
            4.0,
        );
        let span = self.max - self.min;
        let ratio = if span > 0.0 {
            f64_f32(((self.value - self.min) / span).clamp(0.0, 1.0))
        } else {
            0.0
        };
        let x = ratio * (WIDTH - hs);
        let accent = if self.disabled {
            view::gray(300, theme, scale)
        } else {
            view::accent_color(theme, scale)
        };
        let fs = view::font(self.size, scale);
        let fg = self.label_color(theme, scale);
        let head = View::row()
            .between()
            .align_center()
            .with(View::text(self.label.clone(), fs, 400.0, fg))
            .with(View::text(format!("{}", self.value), fs, 400.0, fg));
        let control = View::boxed()
            .size(WIDTH, ch)
            .with(
                View::boxed()
                    .size(WIDTH, t)
                    .at(0.0, (ch - t) / 2.0)
                    .radius(t / 2.0)
                    .fill(view::gray(300, theme, scale)),
            )
            .with(
                View::boxed()
                    .size(x + hs / 2.0, t)
                    .at(0.0, (ch - t) / 2.0)
                    .radius(t / 2.0)
                    .fill(accent),
            )
            .with(
                View::boxed()
                    .size(hs, hs)
                    .at(x, (ch - hs) / 2.0)
                    .radius(hs / 2.0)
                    .fill(view::gray(50, theme, scale))
                    .border(2.0, accent),
            );
        View::column()
            .width(WIDTH)
            .gap(4.0)
            .stretch()
            .with(head)
            .with(control)
    }
}
