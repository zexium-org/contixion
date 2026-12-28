//! 1 行テキスト入力の State・Action・Reducer。IME のプリエディットを含む。
//!
//! 位置はすべて UTF-8 のバイト位置。カーソル移動と削除は書記素クラスタ単位。

use std::ops::Range;

use contixion_core::{Effect, Reducer};
use unicode_segmentation::UnicodeSegmentation;

use crate::input::{ImeEvent, Input, Key};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Preedit {
    pub text: String,
    /// `text` 内のバイト範囲。`None` はカーソル非表示。範囲が空でなければ変換対象の節。
    pub cursor: Option<(usize, usize)>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TextInputState {
    pub text: String,
    /// 選択の固定端。
    pub anchor: usize,
    /// 選択の可動端。選択が空のときのカーソル位置。
    pub cursor: usize,
    pub preedit: Option<Preedit>,
    pub ime_enabled: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TextInputAction {
    Insert(String),
    DeleteBackward,
    DeleteForward,
    MoveLeft { extend: bool },
    MoveRight { extend: bool },
    MoveHome { extend: bool },
    MoveEnd { extend: bool },
    SelectAll,
    SetCursor { index: usize, extend: bool },
    Ime(ImeEvent),
}

/// 描画用の文字列。プリエディットは選択範囲を置き換えて挿入する。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Composition {
    pub text: String,
    /// `text` 内のプリエディットのバイト範囲。
    pub preedit: Option<Range<usize>>,
    /// `preedit` 内の変換対象の節 (強調して描く範囲)。
    pub emphasis: Option<Range<usize>>,
    /// `text` 内のカーソル位置。`None` は非表示。
    pub caret: Option<usize>,
}

impl Composition {
    /// 候補ウィンドウの基準位置。カーソル、なければプリエディットの先頭。
    #[must_use]
    pub fn ime_anchor(&self) -> usize {
        self.caret
            .or_else(|| self.preedit.as_ref().map(|r| r.start))
            .unwrap_or(0)
    }
}

impl TextInputState {
    #[must_use]
    pub fn selection(&self) -> Range<usize> {
        let start = self.text.floor_char_boundary(self.anchor.min(self.cursor));
        let end = self.text.floor_char_boundary(self.anchor.max(self.cursor));
        start..end
    }

    #[must_use]
    pub fn selected_text(&self) -> &str {
        &self.text[self.selection()]
    }

    #[must_use]
    pub fn composition(&self) -> Composition {
        let Some(preedit) = &self.preedit else {
            return Composition {
                text: self.text.clone(),
                preedit: None,
                emphasis: None,
                caret: Some(self.text.floor_char_boundary(self.cursor)),
            };
        };
        let selection = self.selection();
        let start = selection.start;
        let mut text = String::with_capacity(self.text.len() + preedit.text.len());
        text.push_str(&self.text[..start]);
        text.push_str(&preedit.text);
        text.push_str(&self.text[selection.end..]);
        let local = |offset: usize| preedit.text.floor_char_boundary(offset);
        let (emphasis, caret) = match preedit.cursor {
            Some((begin, end)) => {
                let (begin, end) = (local(begin.min(end)), local(begin.max(end)));
                (
                    (begin < end).then_some(start + begin..start + end),
                    Some(start + end),
                )
            }
            None => (None, None),
        };
        Composition {
            text,
            preedit: Some(start..start + preedit.text.len()),
            emphasis,
            caret,
        }
    }

    fn is_collapsed(&self) -> bool {
        self.selection().is_empty()
    }

    const fn move_to(&mut self, index: usize, extend: bool) {
        self.cursor = index;
        if !extend {
            self.anchor = index;
        }
    }

    fn replace_selection(&mut self, replacement: &str) {
        let range = self.selection();
        self.text.replace_range(range.clone(), replacement);
        self.cursor = range.start + replacement.len();
        self.anchor = self.cursor;
    }

    fn apply_ime(&mut self, event: ImeEvent) {
        match event {
            ImeEvent::Enabled => self.ime_enabled = true,
            ImeEvent::Disabled => {
                self.ime_enabled = false;
                self.preedit = None;
            }
            ImeEvent::Preedit { text, cursor } => {
                self.preedit = (!text.is_empty()).then_some(Preedit { text, cursor });
            }
            ImeEvent::Commit(text) => {
                self.preedit = None;
                if !text.is_empty() {
                    self.replace_selection(&text);
                }
            }
        }
    }

    /// プリエディット中は IME が入力を所有するため、IME 以外の Action を無視する。
    fn apply(&mut self, action: TextInputAction) {
        use TextInputAction::{
            DeleteBackward, DeleteForward, Ime, Insert, MoveEnd, MoveHome, MoveLeft, MoveRight,
            SelectAll, SetCursor,
        };
        if let Ime(event) = action {
            return self.apply_ime(event);
        }
        if self.preedit.is_some() {
            return;
        }
        let collapsed = self.is_collapsed();
        let selection = self.selection();
        match action {
            Insert(text) => self.replace_selection(&text),
            DeleteBackward => {
                if collapsed {
                    self.anchor = previous_boundary(&self.text, self.cursor);
                }
                self.replace_selection("");
            }
            DeleteForward => {
                if collapsed {
                    self.anchor = next_boundary(&self.text, self.cursor);
                }
                self.replace_selection("");
            }
            MoveLeft { extend } => {
                let index = if extend || collapsed {
                    previous_boundary(&self.text, self.cursor)
                } else {
                    selection.start
                };
                self.move_to(index, extend);
            }
            MoveRight { extend } => {
                let index = if extend || collapsed {
                    next_boundary(&self.text, self.cursor)
                } else {
                    selection.end
                };
                self.move_to(index, extend);
            }
            MoveHome { extend } => self.move_to(0, extend),
            MoveEnd { extend } => self.move_to(self.text.len(), extend),
            SelectAll => {
                self.anchor = 0;
                self.cursor = self.text.len();
            }
            SetCursor { index, extend } => {
                self.move_to(boundary_at_or_before(&self.text, index), extend);
            }
            Ime(_) => unreachable!("handled above"),
        }
    }
}

/// `index` 以前で最大の書記素クラスタ境界。
#[must_use]
pub fn boundary_at_or_before(text: &str, index: usize) -> usize {
    if index >= text.len() {
        return text.len();
    }
    text.grapheme_indices(true)
        .map(|(start, _)| start)
        .take_while(|start| *start <= index)
        .last()
        .unwrap_or(0)
}

fn previous_boundary(text: &str, index: usize) -> usize {
    let index = boundary_at_or_before(text, index);
    text[..index]
        .grapheme_indices(true)
        .next_back()
        .map_or(0, |(start, _)| start)
}

fn next_boundary(text: &str, index: usize) -> usize {
    let index = boundary_at_or_before(text, index);
    text[index..]
        .graphemes(true)
        .next()
        .map_or(text.len(), |g| index + g.len())
}

/// 入力を Action へ変換する。`ImeEvent` はそのまま、`Key`・`Text` は編集操作へ。
#[must_use]
pub fn action_for(input: &Input) -> Option<TextInputAction> {
    use TextInputAction::{
        DeleteBackward, DeleteForward, Ime, Insert, MoveEnd, MoveHome, MoveLeft, MoveRight,
        SelectAll,
    };
    match input {
        Input::Ime(event) => Some(Ime(event.clone())),
        Input::Text(text) => Some(Insert(text.clone())),
        Input::Key { key, modifiers } => {
            let extend = modifiers.shift;
            match key {
                Key::ArrowLeft => Some(MoveLeft { extend }),
                Key::ArrowRight => Some(MoveRight { extend }),
                Key::Home => Some(MoveHome { extend }),
                Key::End => Some(MoveEnd { extend }),
                Key::Backspace => Some(DeleteBackward),
                Key::Delete => Some(DeleteForward),
                Key::Character('a') if modifiers.command() => Some(SelectAll),
                _ => None,
            }
        }
        _ => None,
    }
}

pub struct TextInput;

impl Reducer for TextInput {
    type State = TextInputState;
    type Action = TextInputAction;

    fn reduce(
        &mut self,
        state: &mut TextInputState,
        action: TextInputAction,
    ) -> Effect<TextInputAction> {
        state.apply(action);
        Effect::none()
    }
}

#[cfg(test)]
mod tests;
