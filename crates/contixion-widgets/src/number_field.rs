//! NumberField ウィジェット (SWC 準拠)。

use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_layout::{AUTO, Axis, LayoutKind, LayoutNode, Paint};
use contixion_tokens::{Scale, Theme, TokenName};

use crate::common::{Size, resolve_color_or, resolve_length_or};

#[derive(Debug, Clone, PartialEq)]
pub struct NumberFieldState {
    pub value: Option<f64>,
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub step: f64,
    pub size: Size,
    pub disabled: bool,
    pub readonly: bool,
    pub hovered: bool,
    pub focused: bool,
}

impl Default for NumberFieldState {
    fn default() -> Self {
        Self {
            value: None,
            min: None,
            max: None,
            step: 1.0,
            size: Size::M,
            disabled: false,
            readonly: false,
            hovered: false,
            focused: false,
        }
    }
}

impl NumberFieldState {
    pub fn new(val: Option<f64>) -> Self {
        Self {
            value: val,
            ..Self::default()
        }
    }

    pub fn height(&self, scale: Scale) -> f32 {
        let tok = match self.size {
            Size::S => TokenName::ComponentHeight75,
            Size::M => TokenName::ComponentHeight100,
            Size::L => TokenName::ComponentHeight200,
            Size::XL => TokenName::ComponentHeight300,
        };
        resolve_length_or(
            Some(tok),
            Theme::Light,
            scale,
            match self.size {
                Size::S => 24.0,
                Size::M => 32.0,
                Size::L => 40.0,
                Size::XL => 48.0,
            },
        )
    }

    pub fn text_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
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
        Role::SpinButton
    }

    pub fn layout_node(&self, scale: Scale) -> LayoutNode {
        let height = self.height(scale);

        LayoutNode {
            kind: LayoutKind::Box as u32,
            axis: Axis::Row as u32,
            size: [AUTO, height],
            ..LayoutNode::default()
        }
    }

    pub fn paint(&self, theme: Theme, scale: Scale) -> Paint {
        Paint::solid(self.text_color(theme, scale))
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum NumberFieldAction {
    SetValue(Option<f64>),
    StepUp,
    StepDown,
    Hover(bool),
    Focus(bool),
    SetDisabled(bool),
}

#[derive(Debug, Default, Clone, Copy)]
pub struct NumberField;

impl Reducer for NumberField {
    type State = NumberFieldState;
    type Action = NumberFieldAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        if state.disabled && !matches!(action, NumberFieldAction::SetDisabled(_)) {
            return Effect::none();
        }
        if state.readonly
            && matches!(
                action,
                NumberFieldAction::StepUp
                    | NumberFieldAction::StepDown
                    | NumberFieldAction::SetValue(_)
            )
        {
            return Effect::none();
        }
        match action {
            NumberFieldAction::SetValue(val) => {
                state.value = val.map(|v| {
                    let mut clamped = v;
                    if let Some(min) = state.min {
                        clamped = clamped.max(min);
                    }
                    if let Some(max) = state.max {
                        clamped = clamped.min(max);
                    }
                    clamped
                });
                Effect::none()
            }
            NumberFieldAction::StepUp => {
                let current = state.value.unwrap_or(0.0);
                let next = current + state.step;
                let clamped = if let Some(max) = state.max {
                    next.min(max)
                } else {
                    next
                };
                state.value = Some(clamped);
                Effect::none()
            }
            NumberFieldAction::StepDown => {
                let current = state.value.unwrap_or(0.0);
                let next = current - state.step;
                let clamped = if let Some(min) = state.min {
                    next.max(min)
                } else {
                    next
                };
                state.value = Some(clamped);
                Effect::none()
            }
            NumberFieldAction::Hover(h) => {
                state.hovered = h;
                Effect::none()
            }
            NumberFieldAction::Focus(f) => {
                state.focused = f;
                Effect::none()
            }
            NumberFieldAction::SetDisabled(d) => {
                state.disabled = d;
                Effect::none()
            }
        }
    }
}
