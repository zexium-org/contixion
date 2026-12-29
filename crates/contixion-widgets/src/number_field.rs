//! `NumberField` ウィジェット (SDD `number-field` 準拠)。
//!
//! SDD に無い `value`・`min`・`max`・`step`・`readonly` は状態が持つ。

use contixion_design_data::components::{
    NumberFieldLabelPosition, NumberFieldNecessityIndicator, NumberFieldSize,
};
use std::ops::{Deref, DerefMut};

use crate::tokens::{Scale, Theme, TokenName};
use accesskit::Role;
use contixion_core::{Effect, Reducer};
pub use contixion_design_data::components::NumberFieldOptions;
use contixion_input::{TextInput, TextInputAction, TextInputState};

use crate::common::{Size, resolve_length_or};

#[derive(Debug, Clone, PartialEq)]
pub struct NumberFieldState {
    pub options: NumberFieldOptions,
    pub value: Option<f64>,
    pub input: TextInputState,
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub step: f64,
    pub readonly: bool,
    /// 表示する小数の桁数。`None` は値のまま。
    pub precision: Option<usize>,
    /// 横ドラッグ 1 px あたりの増減。0 はドラッグで変えない。
    pub scrub_rate: f64,
    scrub: Option<Scrub>,
    pub hovered: bool,
    pub focused: bool,
}

impl Default for NumberFieldState {
    fn default() -> Self {
        Self {
            options: NumberFieldOptions::default(),
            value: None,
            input: TextInputState::default(),
            min: None,
            max: None,
            step: 1.0,
            readonly: false,
            precision: None,
            scrub_rate: 0.0,
            scrub: None,
            hovered: false,
            focused: false,
        }
    }
}

impl Deref for NumberFieldState {
    type Target = NumberFieldOptions;

    fn deref(&self) -> &Self::Target {
        &self.options
    }
}

impl DerefMut for NumberFieldState {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.options
    }
}

fn format_number(value: Option<f64>, precision: Option<usize>) -> String {
    value.map_or_else(String::new, |v| match precision {
        Some(digits) => format!("{v:.digits$}"),
        None if v.fract() == 0.0 => format!("{v:.0}"),
        None => v.to_string(),
    })
}

/// クリックとドラッグを分ける移動量 (px)。
const SCRUB_START: f32 = 3.0;

/// 押下から解放までの横ドラッグ。
#[derive(Debug, Clone, Copy, PartialEq)]
struct Scrub {
    from_x: f32,
    from_value: f64,
    moved: bool,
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
            input: TextInputState::with_text(format_number(val, None)),
            ..Self::default()
        }
    }

    #[must_use]
    pub fn with_options(mut self, options: NumberFieldOptions) -> Self {
        self.options = options;
        self
    }

    #[must_use]
    pub fn with_value(mut self, value: Option<f64>) -> Self {
        self.value = value.map(|value| self.clamp(value));
        self.show();
        self
    }

    #[must_use]
    pub fn with_min(mut self, min: f64) -> Self {
        self.min = Some(min);
        self.value = self.value.map(|value| self.clamp(value));
        self.show();
        self
    }

    #[must_use]
    pub fn with_max(mut self, max: f64) -> Self {
        self.max = Some(max);
        self.value = self.value.map(|value| self.clamp(value));
        self.show();
        self
    }

    #[must_use]
    pub const fn with_step(mut self, step: f64) -> Self {
        self.step = step;
        self
    }

    #[must_use]
    pub const fn with_read_only(mut self, read_only: bool) -> Self {
        self.readonly = read_only;
        self
    }

    #[must_use]
    pub fn with_label(mut self, label: impl Into<String>) -> Self {
        self.options.label = Some(label.into());
        self
    }

    #[must_use]
    pub fn with_help_text(mut self, help_text: impl Into<String>) -> Self {
        self.options.help_text = Some(help_text.into());
        self
    }

    #[must_use]
    pub fn with_error_message(mut self, message: impl Into<String>) -> Self {
        self.options.error_message = Some(message.into());
        self.options.is_error = true;
        self
    }

    #[must_use]
    pub const fn with_error(mut self, error: bool) -> Self {
        self.options.is_error = error;
        self
    }

    #[must_use]
    pub const fn with_hidden_label(mut self, hidden: bool) -> Self {
        self.options.hide_label = hidden;
        self
    }

    #[must_use]
    pub const fn with_hidden_stepper(mut self, hidden: bool) -> Self {
        self.options.hide_stepper = hidden;
        self
    }

    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.options.is_disabled = disabled;
        self
    }

    #[must_use]
    pub const fn with_required(mut self, required: bool) -> Self {
        self.options.is_required = required;
        self
    }

    #[must_use]
    pub const fn with_label_position(mut self, position: NumberFieldLabelPosition) -> Self {
        self.options.label_position = position;
        self
    }

    #[must_use]
    pub const fn with_necessity_indicator(
        mut self,
        indicator: NumberFieldNecessityIndicator,
    ) -> Self {
        self.options.necessity_indicator = indicator;
        self
    }

    #[must_use]
    pub fn with_size(mut self, size: impl Into<NumberFieldSize>) -> Self {
        self.options.size = size.into();
        self
    }

    fn clamp(&self, value: f64) -> f64 {
        let value = self.min.map_or(value, |min| value.max(min));
        self.max.map_or(value, |max| value.min(max))
    }

    /// `value` の表記を入力欄へ反映し、カーソルを末尾へ置く。
    /// 値と表示を差し替える。
    pub fn set_value(&mut self, value: Option<f64>) {
        self.value = value.map(|value| self.clamp(value));
        self.show();
    }

    /// ポインタ位置 `x` へのドラッグ。最初の呼び出しが起点になる。
    pub fn scrub_to(&mut self, x: f32) {
        if self.scrub_rate == 0.0 || self.readonly || self.options.is_disabled {
            return;
        }
        let Some(scrub) = &mut self.scrub else {
            self.scrub = self.value.map(|from_value| Scrub {
                from_x: x,
                from_value,
                moved: false,
            });
            return;
        };
        let dx = x - scrub.from_x;
        scrub.moved |= dx.abs() >= SCRUB_START;
        if scrub.moved {
            let value = f64::from(dx).mul_add(self.scrub_rate, scrub.from_value);
            self.set_value(Some(value));
        }
    }

    /// 押下中のドラッグが値を動かし始めたか。
    #[must_use]
    pub fn is_scrubbing(&self) -> bool {
        self.scrub.is_some_and(|scrub| scrub.moved)
    }

    /// ドラッグを終える。値を動かしていたなら `true`。
    pub fn end_scrub(&mut self) -> bool {
        self.scrub.take().is_some_and(|scrub| scrub.moved)
    }

    fn show(&mut self) {
        let text = format_number(self.value, self.precision);
        let end = text.len();
        self.input.text = text;
        self.input.anchor = end;
        self.input.cursor = end;
        self.input.preedit = None;
    }

    fn step_size(&self) -> Size {
        Size::from(self.options.size)
    }

    #[must_use]
    pub fn height(&self, scale: Scale) -> f32 {
        let step = self.step_size();
        let token = step.pick([
            TokenName::ComponentHeight75,
            TokenName::ComponentHeight100,
            TokenName::ComponentHeight200,
            TokenName::ComponentHeight300,
        ]);
        resolve_length_or(
            Some(token),
            Theme::Light,
            scale,
            step.pick([24.0, 32.0, 40.0, 48.0]),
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
    SetHovered(bool),
    SetFocused(bool),
    SetDisabled(bool),
}

#[derive(Debug, Default, Clone, Copy)]
pub struct NumberField;

contixion_widgets_core::impl_interactive!(NumberFieldState, NumberField, NumberFieldAction {
    set_hovered => SetHovered,
    set_focused => SetFocused,
});

impl Reducer for NumberField {
    type State = NumberFieldState;
    type Action = NumberFieldAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        if state.is_disabled && !matches!(action, NumberFieldAction::SetDisabled(_)) {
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
            NumberFieldAction::SetHovered(h) => {
                state.hovered = h;
            }
            NumberFieldAction::SetFocused(f) => {
                state.focused = f;
                if !f {
                    let next = state.value.map(|v| state.clamp(v));
                    state.value = next;
                    state.show();
                }
            }
            NumberFieldAction::SetDisabled(d) => {
                state.options.is_disabled = d;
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
        let step = self.step_size();
        let style = view::FieldStyle {
            size: step,
            height: self.height(scale),
            disabled: self.is_disabled,
            invalid: self.is_error,
            hovered: self.hovered,
            focused: self.focused,
            ..view::FieldStyle::default()
        };
        let field = view::field(theme, scale, &style).with(view::text_edit(
            &self.input,
            "",
            step,
            self.is_disabled,
            self.focused,
            theme,
            scale,
        ));
        if self.hide_stepper {
            return field;
        }
        let button = |button: InfieldButtonState| {
            button
                .with_size(step)
                .with_disabled(self.is_disabled)
                .field_view(theme, scale)
        };
        field.with(
            View::column()
                .with(button(InfieldButtonState::step_up()))
                .with(button(InfieldButtonState::step_down())),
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
