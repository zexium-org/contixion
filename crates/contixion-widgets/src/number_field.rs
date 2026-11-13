//! NumberField ウィジェット (SWC 準拠)。

use accesskit::Role;
use contixion_core::{Effect, Reducer};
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

use crate::view::{self, View};

impl NumberFieldState {
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let style = view::FieldStyle {
            size: self.size,
            height: self.height(scale),
            disabled: self.disabled,
            hovered: self.hovered,
            focused: self.focused,
            ..view::FieldStyle::default()
        };
        let fs = view::font(self.size, scale);
        let text = self.value.map_or_else(String::new, |v| {
            if v.fract() == 0.0 {
                format!("{v:.0}")
            } else {
                v.to_string()
            }
        });
        let step = view::subdued_color(theme, scale);
        view::field(theme, scale, &style)
            .with(view::field_text(&text, "", self.size, self.disabled, theme, scale).grow(1.0))
            .with(
                View::column()
                    .align_center()
                    .with(view::triangle(view::Direction::Up, fs * 0.5, step))
                    .with(view::triangle(view::Direction::Down, fs * 0.5, step)),
            )
    }
}
