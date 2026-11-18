//! `TextField` ウィジェット (SWC 準拠)。
//!
//! `multiline` は複数行入力 (text area)。高さは既定で `MULTILINE_ROWS` 行分に固定し、内容が超える分はホストが
//! スクロールする (SWC: 固定の高さで、超えるとスクロール)。`grows` は内容の行数に高さを合わせる。
//! 折り返しはホストが `contixion-text` の `LineMap` で行い、各行の描画範囲を `view_with_lines` へ渡す。

use std::ops::Range;

use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_input::{TextInput, TextInputAction, TextInputState};
use contixion_tokens::{Scale, Theme, TokenName};

use crate::common::{Size, resolve_length_or};

/// `multiline` で `grows` でないときの表示行数。SWC 1.12.6 に行数の指定はなく、NeoUtl の既定値。
pub const MULTILINE_ROWS: usize = 3;

/// 複数行入力の上下の余白。
const AREA_PAD_Y: f32 = 6.0;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextFieldState {
    pub input: TextInputState,
    pub placeholder: String,
    pub size: Size,
    pub multiline: bool,
    /// `multiline` のとき、高さを内容の行数に合わせる。
    pub grows: bool,
    pub disabled: bool,
    pub readonly: bool,
    pub invalid: bool,
    pub quiet: bool,
    pub hovered: bool,
    pub focused: bool,
}

impl Default for TextFieldState {
    fn default() -> Self {
        Self {
            input: TextInputState::default(),
            placeholder: String::new(),
            size: Size::M,
            multiline: false,
            grows: false,
            disabled: false,
            readonly: false,
            invalid: false,
            quiet: false,
            hovered: false,
            focused: false,
        }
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

    /// 複数行入力の 1 行の高さ。
    #[must_use]
    pub fn line_height(&self, scale: Scale) -> f32 {
        view::line_height(self.size, scale)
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
    Hover(bool),
    Focus(bool),
}

#[derive(Debug, Default, Clone, Copy)]
pub struct TextField;

impl Reducer for TextField {
    type State = TextFieldState;
    type Action = TextFieldAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        if state.disabled && !matches!(action, TextFieldAction::SetDisabled(_)) {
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
                state.disabled = d;
                Effect::none()
            }
            TextFieldAction::SetReadonly(r) => {
                state.readonly = r;
                Effect::none()
            }
            TextFieldAction::SetInvalid(i) => {
                state.invalid = i;
                Effect::none()
            }
            TextFieldAction::SetQuiet(q) => {
                state.quiet = q;
                Effect::none()
            }
            TextFieldAction::Hover(h) => {
                state.hovered = h;
                Effect::none()
            }
            TextFieldAction::Focus(f) => {
                state.focused = f;
                Effect::none()
            }
        }
    }
}

use crate::num::usize_f32;
use crate::view::{self, View};

impl TextFieldState {
    const fn field_style(&self, height: f32) -> view::FieldStyle {
        view::FieldStyle {
            size: self.size,
            height,
            disabled: self.disabled,
            invalid: self.invalid,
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
            self.size,
            self.disabled,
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
