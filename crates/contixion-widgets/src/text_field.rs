//! `TextField` ウィジェット (SDD `text-field` 準拠)。
//!
//! SDD に無い `placeholder`・`multiline`・`grows`・`readonly`・`quiet` は状態が持つ。
//!
//! `multiline` は複数行入力 (text area)。高さは既定で `MULTILINE_ROWS` 行分に固定し、内容が超える分はホストが
//! スクロールする (SWC: 固定の高さで、超えるとスクロール)。`grows` は内容の行数に高さを合わせる。
//! 折り返しはホストが `contixion-text` の `LineMap` で行い、各行の描画範囲を `view_with_lines` へ渡す。

use contixion_design_data::components::{
    TextFieldInputType, TextFieldLabelPosition, TextFieldNecessityIndicator, TextFieldSize,
};
use std::ops::{Deref, DerefMut, Range};

use crate::tokens::{Scale, Theme, TokenName};
use accesskit::Role;
use contixion_core::{Effect, Reducer};
pub use contixion_design_data::components::TextFieldOptions;
use contixion_input::{TextInput, TextInputAction, TextInputState};

use crate::common::{Size, resolve_length_or};

/// `multiline` で `grows` でないときの表示行数。SWC 1.12.6 に行数の指定はなく、NeoUtl の既定値。
pub const MULTILINE_ROWS: usize = 3;

/// 複数行入力の上下の余白。
const AREA_PAD_Y: f32 = 6.0;

#[derive(Debug, Clone, PartialEq, Default)]
pub struct TextFieldState {
    pub options: TextFieldOptions,
    pub input: TextInputState,
    pub placeholder: String,
    pub multiline: bool,
    /// `multiline` のとき、高さを内容の行数に合わせる。
    pub grows: bool,
    pub readonly: bool,
    pub quiet: bool,
    pub hovered: bool,
    pub focused: bool,
}

impl Deref for TextFieldState {
    type Target = TextFieldOptions;

    fn deref(&self) -> &Self::Target {
        &self.options
    }
}

impl DerefMut for TextFieldState {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.options
    }
}

impl TextFieldState {
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            input: TextInputState::with_text(text),
            ..Self::default()
        }
    }

    #[must_use]
    pub fn with_options(mut self, options: TextFieldOptions) -> Self {
        self.options = options;
        self
    }

    #[must_use]
    pub fn with_text(mut self, text: impl Into<String>) -> Self {
        self.input = TextInputState::with_text(text);
        self
    }

    #[must_use]
    pub fn with_placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    #[must_use]
    pub const fn with_multiline(mut self, multiline: bool) -> Self {
        self.multiline = multiline;
        self
    }

    #[must_use]
    pub const fn with_grows(mut self, grows: bool) -> Self {
        self.grows = grows;
        self
    }

    #[must_use]
    pub const fn with_read_only(mut self, read_only: bool) -> Self {
        self.readonly = read_only;
        self
    }

    #[must_use]
    pub const fn with_quiet(mut self, quiet: bool) -> Self {
        self.quiet = quiet;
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
    pub const fn with_character_count(mut self, character_count: bool) -> Self {
        self.options.has_character_count = character_count;
        self
    }

    #[must_use]
    pub const fn with_hidden_label(mut self, hidden: bool) -> Self {
        self.options.hide_label = hidden;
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
    pub const fn with_show_valid_icon(mut self, show_valid_icon: bool) -> Self {
        self.options.show_valid_icon = show_valid_icon;
        self
    }

    #[must_use]
    pub const fn with_input_type(mut self, input_type: TextFieldInputType) -> Self {
        self.options.input_type = input_type;
        self
    }

    #[must_use]
    pub const fn with_label_position(mut self, position: TextFieldLabelPosition) -> Self {
        self.options.label_position = position;
        self
    }

    #[must_use]
    pub const fn with_necessity_indicator(
        mut self,
        indicator: TextFieldNecessityIndicator,
    ) -> Self {
        self.options.necessity_indicator = indicator;
        self
    }

    #[must_use]
    pub fn with_pattern(mut self, pattern: impl Into<String>) -> Self {
        self.options.pattern = Some(pattern.into());
        self
    }

    #[must_use]
    pub fn with_size(mut self, size: impl Into<TextFieldSize>) -> Self {
        self.options.size = size.into();
        self
    }

    #[must_use]
    pub const fn with_width(mut self, width: f64) -> Self {
        self.options.width = Some(width);
        self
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

    /// 複数行入力の 1 行の高さ。
    #[must_use]
    pub fn line_height(&self, scale: Scale) -> f32 {
        view::line_height(self.step_size(), scale)
    }

    /// 複数行入力の本文領域の高さ。`grows` は `line_count` 行分、そうでなければ `MULTILINE_ROWS` 行分。
    #[must_use]
    pub fn area_height(&self, scale: Scale, line_count: usize) -> f32 {
        let rows = if self.grows {
            line_count.max(1)
        } else {
            MULTILINE_ROWS
        };
        usize_f32(rows) * self.line_height(scale)
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        if self.multiline {
            Role::MultilineTextInput
        } else {
            Role::TextInput
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TextFieldAction {
    Input(TextInputAction),
    SetText(String),
    SetPlaceholder(String),
    SetMultiline(bool),
    SetGrows(bool),
    SetDisabled(bool),
    SetReadonly(bool),
    SetInvalid(bool),
    SetQuiet(bool),
    SetHovered(bool),
    SetFocused(bool),
}

#[derive(Debug, Default, Clone, Copy)]
pub struct TextField;

contixion_widgets_core::impl_interactive!(TextFieldState, TextField, TextFieldAction {
    set_hovered => SetHovered,
    set_focused => SetFocused,
});

impl Reducer for TextField {
    type State = TextFieldState;
    type Action = TextFieldAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        if state.is_disabled && !matches!(action, TextFieldAction::SetDisabled(_)) {
            return Effect::none();
        }
        match action {
            TextFieldAction::Input(input_act) => {
                if state.readonly {
                    Effect::none()
                } else {
                    let eff = TextInput.reduce(&mut state.input, input_act);
                    eff.map(TextFieldAction::Input)
                }
            }
            TextFieldAction::SetText(text) => {
                let len = text.len();
                state.input.text = text;
                state.input.anchor = len;
                state.input.cursor = len;
                state.input.preedit = None;
                state.input.goal_x = None;
                Effect::none()
            }
            TextFieldAction::SetPlaceholder(p) => {
                state.placeholder = p;
                Effect::none()
            }
            TextFieldAction::SetMultiline(m) => {
                state.multiline = m;
                Effect::none()
            }
            TextFieldAction::SetGrows(g) => {
                state.grows = g;
                Effect::none()
            }
            TextFieldAction::SetDisabled(d) => {
                state.options.is_disabled = d;
                Effect::none()
            }
            TextFieldAction::SetReadonly(r) => {
                state.readonly = r;
                Effect::none()
            }
            TextFieldAction::SetInvalid(i) => {
                state.options.is_error = i;
                Effect::none()
            }
            TextFieldAction::SetQuiet(q) => {
                state.quiet = q;
                Effect::none()
            }
            TextFieldAction::SetHovered(h) => {
                state.hovered = h;
                Effect::none()
            }
            TextFieldAction::SetFocused(f) => {
                state.focused = f;
                Effect::none()
            }
        }
    }
}

use crate::num::usize_f32;
use crate::view::{self, View};

impl TextFieldState {
    fn field_style(&self, height: f32) -> view::FieldStyle {
        view::FieldStyle {
            size: self.step_size(),
            height,
            disabled: self.is_disabled,
            invalid: self.is_error,
            quiet: self.quiet,
            hovered: self.hovered,
            focused: self.focused,
            pill: false,
        }
    }

    /// 折り返さない描画。`multiline` は `\n` で区切った行を描く。折り返すには `view_with_lines` を使う。
    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        if self.multiline {
            let lines = view::hard_lines(&self.input.composition().text);
            return self.view_with_lines(theme, scale, &lines);
        }
        let style = self.field_style(self.height(scale));
        view::field(theme, scale, &style).with(view::text_edit(
            &self.input,
            &self.placeholder,
            self.step_size(),
            self.is_disabled,
            self.focused,
            theme,
            scale,
        ))
    }

    /// `lines` は描画文字列 (`input.composition().text`) 上の各行の描画範囲。`multiline` でなければ `view` と同じ。
    /// 欄の幅は呼び出し側が `View::width` で決める。
    #[must_use]
    pub fn view_with_lines(&self, theme: Theme, scale: Scale, lines: &[Range<usize>]) -> View {
        if !self.multiline {
            return self.view(theme, scale);
        }
        let area = self.area_height(scale, lines.len());
        let style = self.field_style(2.0_f32.mul_add(AREA_PAD_Y, area).max(self.height(scale)));
        view::field(theme, scale, &style).with(
            view::text_area(&self.input, lines, &self.placeholder, &style, theme, scale)
                .height(area),
        )
    }

    /// 欄の根から本文までの前順距離。`multiline` では内容を切り取る根 (`Clip`)。
    #[must_use]
    pub const fn text_node() -> usize {
        1
    }

    /// 欄の根からキャレットまでの前順距離。`multiline` では `view` と同じ折り返さない行で数える。
    #[must_use]
    pub fn caret_node(&self) -> Option<usize> {
        if self.multiline {
            let lines = view::hard_lines(&self.input.composition().text);
            return self.caret_node_in(&lines);
        }
        view::caret_offset(&self.input).map(|offset| Self::text_node() + offset)
    }

    /// `view_with_lines` に渡した `lines` での、欄の根からキャレットまでの前順距離。
    #[must_use]
    pub fn caret_node_in(&self, lines: &[Range<usize>]) -> Option<usize> {
        if !self.multiline {
            return self.caret_node();
        }
        view::area_caret_offset(&self.input, lines).map(|offset| Self::text_node() + offset)
    }

    /// `view_with_lines` に渡した `lines` での、欄の根から `line` 行目の row までの前順距離。
    /// `multiline` でなければ `None`。
    #[must_use]
    pub fn line_node(&self, lines: &[Range<usize>], line: usize) -> Option<usize> {
        if !self.multiline {
            return None;
        }
        view::area_row_offsets(&self.input, lines)
            .get(line)
            .map(|offset| Self::text_node() + offset)
    }
}
