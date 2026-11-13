//! Slider ウィジェット (SWC 準拠)。

use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_layout::{AUTO, Axis, LayoutKind, LayoutNode, Paint};
use contixion_tokens::{Scale, Theme, TokenName};

use crate::common::{Size, resolve_color_or, resolve_length_or};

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
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            ..Self::default()
        }
    }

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

    pub fn label_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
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

    pub fn role(&self) -> Role {
        Role::Slider
    }

    pub fn layout_node(&self, scale: Scale) -> LayoutNode {
        let height = self.control_height(scale);

        LayoutNode {
            kind: LayoutKind::Box as u32,
            axis: Axis::Row as u32,
            size: [AUTO, height],
            ..LayoutNode::default()
        }
    }

    pub fn paint(&self, theme: Theme, scale: Scale) -> Paint {
        Paint::solid(self.label_color(theme, scale))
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
                Effect::none()
            }
            SliderAction::StepUp => {
                state.value = (state.value + state.step).clamp(state.min, state.max);
                Effect::none()
            }
            SliderAction::StepDown => {
                state.value = (state.value - state.step).clamp(state.min, state.max);
                Effect::none()
            }
            SliderAction::Hover(h) => {
                state.hovered = h;
                Effect::none()
            }
            SliderAction::Focus(f) => {
                state.focused = f;
                Effect::none()
            }
            SliderAction::SetDisabled(d) => {
                state.disabled = d;
                Effect::none()
            }
        }
    }
}
