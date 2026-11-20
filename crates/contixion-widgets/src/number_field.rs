//! `NumberField` ウィジェット (SWC 準拠)。

use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_input::{TextInput, TextInputAction, TextInputState};
use contixion_tokens::{Scale, Theme, TokenName};

use crate::common::{Size, resolve_length_or};

#[derive(Debug, Clone, PartialEq)]
pub struct NumberFieldState {
    pub value: Option<f64>,
    pub input: TextInputState,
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
            input: TextInputState::default(),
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

fn format_number(value: Option<f64>) -> String {
    value.map_or_else(String::new, |v| {
        if v.fract() == 0.0 {
            format!("{v:.0}")
        } else {
            v.to_string()
        }
    })
}

/// 数値欄が受け付ける編集。挿入は数字・小数点・負号に限り、IME は受け付けない。
fn numeric(action: TextInputAction) -> Option<TextInputAction> {
    match action {
        TextInputAction::Insert(text) => {
            let kept: String = text
                .chars()
                .filter(|c| c.is_ascii_digit() || matches!(c, '.' | '-'))
                .collect();
            (!kept.is_empty()).then_some(TextInputAction::Insert(kept))
        }
        TextInputAction::Ime(_) => None,
        other => Some(other),
    }
}

impl NumberFieldState {
    #[must_use]
    pub fn new(val: Option<f64>) -> Self {
        Self {
            value: val,
            input: TextInputState::with_text(format_number(val)),
            ..Self::default()
        }
    }

    fn clamp(&self, value: f64) -> f64 {
        let value = self.min.map_or(value, |min| value.max(min));
        self.max.map_or(value, |max| value.min(max))
    }

    /// `value` の表記を入力欄へ反映し、カーソルを末尾へ置く。
    fn show(&mut self) {
        let text = format_number(self.value);
        let end = text.len();
        self.input.text = text;
        self.input.anchor = end;
        self.input.cursor = end;
        self.input.preedit = None;
    }

    #[must_use]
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

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::SpinButton
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum NumberFieldAction {
    Input(TextInputAction),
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
                NumberFieldAction::Input(_)
                    | NumberFieldAction::StepUp
                    | NumberFieldAction::StepDown
                    | NumberFieldAction::SetValue(_)
            )
        {
            return Effect::none();
        }
        match action {
            NumberFieldAction::Input(input_act) => {
                let Some(input_act) = numeric(input_act) else {
                    return Effect::none();
                };
                let effect = TextInput
                    .reduce(&mut state.input, input_act)
                    .map(NumberFieldAction::Input);
                state.value = state.input.text.parse().ok();
                return effect;
            }
            NumberFieldAction::SetValue(val) => {
                let next = val.map(|v| state.clamp(v));
                state.value = next;
                state.show();
            }
            NumberFieldAction::StepUp => {
                let next = state.value.unwrap_or(0.0) + state.step;
                state.value = Some(state.max.map_or(next, |max| next.min(max)));
                state.show();
            }
            NumberFieldAction::StepDown => {
                let next = state.value.unwrap_or(0.0) - state.step;
                state.value = Some(state.min.map_or(next, |min| next.max(min)));
                state.show();
            }
            NumberFieldAction::Hover(h) => {
                state.hovered = h;
            }
            NumberFieldAction::Focus(f) => {
                state.focused = f;
                if !f {
                    let next = state.value.map(|v| state.clamp(v));
                    state.value = next;
                    state.show();
                }
            }
            NumberFieldAction::SetDisabled(d) => {
                state.disabled = d;
            }
        }
        Effect::none()
    }
}

use crate::infield_button::InfieldButtonState;
use crate::view::{self, View};

impl NumberFieldState {
    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let style = view::FieldStyle {
            size: self.size,
            height: self.height(scale),
            disabled: self.disabled,
            hovered: self.hovered,
            focused: self.focused,
            ..view::FieldStyle::default()
        };
        view::field(theme, scale, &style)
            .with(view::text_edit(
                &self.input,
                "",
                self.size,
                self.disabled,
                self.focused,
                theme,
                scale,
            ))
            .with(
                View::column()
                    .with(
                        InfieldButtonState::step_up()
                            .with_size(self.size)
                            .with_disabled(self.disabled)
                            .field_view(theme, scale),
                    )
                    .with(
                        InfieldButtonState::step_down()
                            .with_size(self.size)
                            .with_disabled(self.disabled)
                            .field_view(theme, scale),
                    ),
            )
    }

    /// 欄の根から本文までの前順距離。
    #[must_use]
    pub const fn text_node() -> usize {
        1
    }

    /// 欄の根からキャレットまでの前順距離。
    #[must_use]
    pub fn caret_node(&self) -> Option<usize> {
        view::caret_offset(&self.input).map(|offset| Self::text_node() + offset)
    }
}
