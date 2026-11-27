//! `TextArea` ウィジェット (SDD `text-area` 準拠)。複数行の文字入力。
//!
//! 本文は `input` が唯一の保持先で、`options.value` は使わない。`input_type` は文字列の扱いを変えない。
//! 高さは `options.height` (欄全体)。未指定なら `MULTILINE_ROWS` 行分で、超える分はホストがスクロールする。
//! 折り返しはホストが `contixion-text` の `LineMap` で行い、各行の描画範囲を `field_view` へ渡す。
//! `field_view` の節点配置は `TextField` の `multiline` と同じで、`text_node`・`caret_node_in`・`line_node` が使える。
//! 無効のとき `SetDisabled` 以外は無視する。

use std::ops::{Deref, DerefMut, Range};

use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_design_data::components::TextAreaLabelPosition;
pub use contixion_design_data::components::TextAreaOptions;
use contixion_icons::IconName;
use contixion_input::{TextInput, TextInputAction, TextInputState};

use crate::common::{Size, token_length};
use crate::labelled::{Caption, labelled};
use crate::num::{f64_f32, usize_f32};
use crate::text_field::MULTILINE_ROWS;
use crate::tokens::{Scale, Theme};
use crate::view::{self, FieldStyle, View};

/// 本文領域の上下の余白。
const AREA_PAD_Y: f32 = 6.0;

#[derive(Debug, Clone, PartialEq, Default)]
pub struct TextAreaState {
    pub options: TextAreaOptions,
    pub input: TextInputState,
    pub placeholder: String,
    pub hovered: bool,
    pub focused: bool,
}

impl Deref for TextAreaState {
    type Target = TextAreaOptions;

    fn deref(&self) -> &Self::Target {
        &self.options
    }
}

impl DerefMut for TextAreaState {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.options
    }
}

impl TextAreaState {
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            input: TextInputState::with_text(text),
            ..Self::default()
        }
    }

    #[must_use]
    pub fn with_label(mut self, label: impl Into<String>) -> Self {
        self.options.label = Some(label.into());
        self
    }

    fn step(&self) -> Size {
        Size::from(self.options.size)
    }

    /// 文字数 (Unicode のスカラー値)。
    #[must_use]
    pub fn character_count(&self) -> usize {
        self.input.text.chars().count()
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::MultilineTextInput
    }

    /// 本文領域の高さ。`options.height` があれば欄全体からの余白を除いた値、なければ `MULTILINE_ROWS` 行分。
    #[must_use]
    pub fn area_height(&self, scale: Scale) -> f32 {
        let line = view::line_height(self.step(), scale);
        self.options
            .height
            .map_or_else(
                || usize_f32(MULTILINE_ROWS) * line,
                |height| 2.0_f32.mul_add(-AREA_PAD_Y, f64_f32(height)),
            )
            .max(line)
    }

    /// 欄全体の高さ。`text-area-minimum-height` を下限にする。
    #[must_use]
    pub fn field_height(&self, scale: Scale) -> f32 {
        2.0_f32
            .mul_add(AREA_PAD_Y, self.area_height(scale))
            .max(token_length("text-area-minimum-height", scale, 56.0))
    }

    fn style(&self, scale: Scale) -> FieldStyle {
        FieldStyle {
            size: self.step(),
            height: self.field_height(scale),
            disabled: self.options.is_disabled,
            invalid: self.options.is_error,
            quiet: false,
            hovered: self.hovered,
            focused: self.focused,
            pill: false,
        }
    }

    /// 欄の描画。`lines` は描画文字列 (`input.composition().text`) 上の各行の描画範囲。
    #[must_use]
    pub fn field_view(&self, theme: Theme, scale: Scale, lines: &[Range<usize>]) -> View {
        let style = self.style(scale);
        let font = view::font(self.step(), scale);
        let valid = (self.options.show_valid_icon
            && !self.options.is_error
            && !self.options.is_disabled
            && !self.input.text.is_empty())
        .then(|| {
            View::icon(
                IconName::Checkmark,
                font * 1.2,
                view::token_color("positive-color-900", theme, scale),
            )
        });
        let alert = self.options.is_error.then(|| {
            View::icon(
                IconName::AlertTriangle,
                font * 1.2,
                view::token_color("negative-color-900", theme, scale),
            )
        });
        let field = view::field(theme, scale, &style)
            .min_width(token_length("text-area-minimum-width", scale, 192.0))
            .with(
                view::text_area(&self.input, lines, &self.placeholder, &style, theme, scale)
                    .height(self.area_height(scale)),
            )
            .with_all(valid)
            .with_all(alert);
        match self.options.width {
            Some(width) => field.width(f64_f32(width)),
            None => field,
        }
    }

    /// ラベル、欄、文字数、補助文を並べた描画。
    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale, lines: &[Range<usize>]) -> View {
        let size = self.step();
        let count = self.options.has_character_count.then(|| {
            View::row().justify_end().with(View::text(
                self.character_count().to_string(),
                view::font(size, scale) - 2.0,
                400.0,
                view::subdued_color(theme, scale),
            ))
        });
        let body = View::column()
            .gap(4.0)
            .with(self.field_view(theme, scale, lines))
            .with_all(count);
        labelled(
            &Caption {
                label: self.options.label.as_deref(),
                hide_label: self.options.hide_label,
                side: matches!(self.options.label_position, TextAreaLabelPosition::Side),
                required: self.options.is_required,
                disabled: self.options.is_disabled,
                invalid: self.options.is_error,
                size,
                description: self.options.help_text.as_deref(),
                error_message: self.options.error_message.as_deref(),
            },
            body,
            theme,
            scale,
        )
    }

    /// `field_view` の根から本文までの前順距離。根は内容を切り取る `Clip`。
    #[must_use]
    pub const fn text_node() -> usize {
        1
    }

    /// `field_view` に渡した `lines` での、欄の根からキャレットまでの前順距離。
    #[must_use]
    pub fn caret_node_in(&self, lines: &[Range<usize>]) -> Option<usize> {
        view::area_caret_offset(&self.input, lines).map(|offset| Self::text_node() + offset)
    }

    /// `field_view` に渡した `lines` での、欄の根から `line` 行目の row までの前順距離。
    #[must_use]
    pub fn line_node(&self, lines: &[Range<usize>], line: usize) -> Option<usize> {
        view::area_row_offsets(&self.input, lines)
            .get(line)
            .map(|offset| Self::text_node() + offset)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TextAreaAction {
    Input(TextInputAction),
    SetText(String),
    SetPlaceholder(String),
    SetDisabled(bool),
    SetInvalid(bool),
    SetHovered(bool),
    SetFocused(bool),
}

#[derive(Debug, Default, Clone, Copy)]
pub struct TextArea;

contixion_widgets_core::impl_interactive!(TextAreaState, TextArea, TextAreaAction {
    set_hovered => SetHovered,
    set_focused => SetFocused,
});

impl Reducer for TextArea {
    type State = TextAreaState;
    type Action = TextAreaAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        if state.options.is_disabled && !matches!(action, TextAreaAction::SetDisabled(_)) {
            return Effect::none();
        }
        match action {
            TextAreaAction::Input(action) => {
                return TextInput
                    .reduce(&mut state.input, action)
                    .map(TextAreaAction::Input);
            }
            TextAreaAction::SetText(text) => {
                let end = text.len();
                state.input.text = text;
                state.input.anchor = end;
                state.input.cursor = end;
                state.input.preedit = None;
                state.input.goal_x = None;
            }
            TextAreaAction::SetPlaceholder(placeholder) => state.placeholder = placeholder,
            TextAreaAction::SetDisabled(disabled) => state.options.is_disabled = disabled,
            TextAreaAction::SetInvalid(invalid) => state.options.is_error = invalid,
            TextAreaAction::SetHovered(hovered) => state.hovered = hovered,
            TextAreaAction::SetFocused(focused) => state.focused = focused,
        }
        Effect::none()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn set_text_moves_cursor_to_end() {
        let mut state = TextAreaState::new("");
        TextArea.reduce(
            &mut state,
            TextAreaAction::SetText("日本語\nabc".to_owned()),
        );
        assert_eq!(state.input.cursor, state.input.text.len());
        assert_eq!(state.character_count(), 7);
    }

    #[test]
    fn disabled_ignores_input() {
        let mut state = TextAreaState::new("a");
        TextArea.reduce(&mut state, TextAreaAction::SetDisabled(true));
        TextArea.reduce(&mut state, TextAreaAction::SetText("b".to_owned()));
        TextArea.reduce(&mut state, TextAreaAction::SetFocused(true));
        assert_eq!(state.input.text, "a");
        assert!(!state.focused);
    }

    #[test]
    fn typing_inserts() {
        let mut state = TextAreaState::new("a");
        TextArea.reduce(
            &mut state,
            TextAreaAction::Input(TextInputAction::Insert("b".to_owned())),
        );
        assert_eq!(state.input.text, "ab");
    }

    #[test]
    fn default_height_is_three_lines() {
        let state = TextAreaState::default();
        let line = view::line_height(Size::M, Scale::Desktop);
        assert!(
            usize_f32(MULTILINE_ROWS)
                .mul_add(-line, state.area_height(Scale::Desktop))
                .abs()
                < 0.01
        );
    }

    #[test]
    fn explicit_height_sets_area() {
        let mut state = TextAreaState::default();
        state.options.height = Some(200.0);
        assert!((state.area_height(Scale::Desktop) - 188.0).abs() < 0.01);
    }
}
