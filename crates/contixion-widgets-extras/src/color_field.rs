//! `ColorField` ウィジェット。

use crate::tokens::{Scale, Theme, TokenName, TokenValue, resolve};
use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_input::{TextInput, TextInputAction, TextInputState};

use crate::common::resolve_color_or;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ColorFieldState {
    pub input: TextInputState,
    pub disabled: bool,
    pub focused: bool,
}

/// 色コード欄が受け付ける編集。挿入は 16 進数字と `#` に限り、IME は受け付けない。
fn hex_only(action: TextInputAction) -> Option<TextInputAction> {
    match action {
        TextInputAction::Insert(text) => {
            let kept: String = text
                .chars()
                .filter(|c| c.is_ascii_hexdigit() || *c == '#')
                .collect();
            (!kept.is_empty()).then_some(TextInputAction::Insert(kept))
        }
        TextInputAction::Ime(_) => None,
        other => Some(other),
    }
}

impl ColorFieldState {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn with_value(value: impl Into<String>) -> Self {
        Self {
            input: TextInputState::with_text(value),
            ..Self::default()
        }
    }

    #[must_use]
    pub fn value(&self) -> &str {
        &self.input.text
    }

    #[must_use]
    pub fn height(&self, scale: Scale) -> f32 {
        match resolve(TokenName::ComponentHeight100, Theme::Light, scale) {
            Some(TokenValue::Length(v)) => v,
            _ => 32.0,
        }
    }

    #[must_use]
    pub fn corner_radius(&self, scale: Scale) -> f32 {
        match resolve(TokenName::CornerRadius100, Theme::Light, scale) {
            Some(TokenValue::Length(v)) => v,
            _ => 4.0,
        }
    }

    #[must_use]
    pub fn text_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        resolve_color_or(
            Some(TokenName::NeutralContentColorDefault),
            theme,
            scale,
            [0.15, 0.15, 0.15, 1.0],
        )
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::TextInput
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ColorFieldAction {
    Input(TextInputAction),
    SetColor(String),
    SetFocused(bool),
    SetDisabled(bool),
}

pub struct ColorField;

contixion_widgets_core::impl_interactive!(ColorFieldState, ColorField, ColorFieldAction {
    set_focused => SetFocused,
});

impl Reducer for ColorField {
    type State = ColorFieldState;
    type Action = ColorFieldAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            ColorFieldAction::Input(input_act) => {
                if state.disabled {
                    return Effect::none();
                }
                let Some(input_act) = hex_only(input_act) else {
                    return Effect::none();
                };
                return TextInput
                    .reduce(&mut state.input, input_act)
                    .map(ColorFieldAction::Input);
            }
            ColorFieldAction::SetColor(c) => {
                if !state.disabled {
                    state.input = TextInputState::with_text(c);
                }
            }
            ColorFieldAction::SetFocused(f) => {
                state.focused = f;
            }
            ColorFieldAction::SetDisabled(d) => {
                state.disabled = d;
            }
        }
        Effect::none()
    }
}

use crate::view::{self, View};

fn parse_hex(value: &str) -> Option<[f32; 4]> {
    let hex = value.strip_prefix('#')?;
    if hex.len() != 6 {
        return None;
    }
    let channel = |i: usize| {
        hex.get(i..i + 2)
            .and_then(|pair| u8::from_str_radix(pair, 16).ok())
            .map(|c| f32::from(c) / 255.0)
    };
    Some([channel(0)?, channel(2)?, channel(4)?, 1.0])
}

impl ColorFieldState {
    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let h = self.height(scale);
        let style = view::FieldStyle {
            height: h,
            disabled: self.disabled,
            focused: self.focused,
            ..view::FieldStyle::default()
        };
        let mut v = view::field(theme, scale, &style);
        if let Some(color) = parse_hex(self.value()) {
            v = v.with(view::disc(h * 0.5, color));
        }
        v.with(view::text_edit(
            &self.input,
            "",
            crate::common::Size::M,
            self.disabled,
            self.focused,
            theme,
            scale,
        ))
    }

    /// 欄の根から本文までの前順距離。有効な色コードのとき、先頭に見本の円が入る。
    #[must_use]
    pub fn text_node(&self) -> usize {
        1 + usize::from(parse_hex(self.value()).is_some())
    }

    /// 欄の根からキャレットまでの前順距離。
    #[must_use]
    pub fn caret_node(&self) -> Option<usize> {
        view::caret_offset(&self.input).map(|offset| self.text_node() + offset)
    }
}
