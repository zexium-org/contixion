//! 1 行テキスト入力の State・Action・Reducer。IME のプリエディットを含む。
//!
//! 位置はすべて UTF-8 のバイト位置。カーソル移動と削除は書記素クラスタ単位。
//!
//! 複数行は改行文字 (`\n`) を含む 1 つの文字列で表す。行の折り返しと、行ごとの位置の変換は描画側 (ホスト) が
//! `contixion-text` の `LineMap` で行い、結果の添字を `SetCursor` と `MoveVertical` で送る。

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
    /// 点滅の消灯中は `true`。
    pub caret_hidden: bool,
    /// 上下移動の目標の x。単位は 1 論理 px の 1/64 (`GOAL_X_PER_PX`)。
    /// `MoveVertical` が設定し、他のカーソル移動・編集・全選択が `None` に戻す。
    pub goal_x: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TextInputAction {
    Insert(String),
    DeleteBackward,
    DeleteForward,
    MoveLeft {
        extend: bool,
    },
    MoveRight {
        extend: bool,
    },
    MoveHome {
        extend: bool,
    },
    MoveEnd {
        extend: bool,
    },
    SelectAll,
    SetCursor {
        index: usize,
        extend: bool,
    },
    /// 上下の行へ動かす。`index` は移動先の添字、`goal_x` は移動後も保つ目標の x (`GOAL_X_PER_PX` 単位)。
    MoveVertical {
        index: usize,
        extend: bool,
        goal_x: u32,
    },
    Ime(ImeEvent),
    SetCaretHidden(bool),
}

/// `TextInputState::goal_x` の単位。1 論理 px あたりの値。
const GOAL_X_PER_PX: f32 = 64.0;

/// 論理 px を `goal_x` の単位へ変換する。四捨五入し、負値と非数は 0、範囲外は `u32::MAX` に飽和する。
#[must_use]
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "`as` の float から整数への変換は飽和し、負値と NaN は 0 になる"
)]
pub fn goal_from_px(px: f32) -> u32 {
    (px * GOAL_X_PER_PX).round() as u32
}

/// `goal_x` を論理 px へ変換する。`goal` は 2^24 以下 (論理 px で 262,144 以下) を前提とする。
#[must_use]
#[expect(
    clippy::cast_precision_loss,
    reason = "引数は 2^24 以下で f32 が厳密に表せる"
)]
pub const fn px_from_goal(goal: u32) -> f32 {
    goal as f32 / GOAL_X_PER_PX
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
    /// カーソルを末尾に置いた状態。
    #[must_use]
    pub fn with_text(text: impl Into<String>) -> Self {
        let text = text.into();
        let end = text.len();
        Self {
            text,
            anchor: end,
            cursor: end,
            ..Self::default()
        }
    }

    #[must_use]
    pub fn selection(&self) -> Range<usize> {
        let start = self.text.floor_char_boundary(self.anchor.min(self.cursor));
        let end = self.text.floor_char_boundary(self.anchor.max(self.cursor));
        start..end
    }

    #[must_use]
    pub fn selected_text(&self) -> &str {
        self.text.get(self.selection()).unwrap_or_default()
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
        text.push_str(self.text.get(..start).unwrap_or_default());
        text.push_str(&preedit.text);
        text.push_str(self.text.get(selection.end..).unwrap_or_default());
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
        self.goal_x = None;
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
        self.goal_x = None;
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

    /// プリエディット中は IME が入力を所有するため、IME と点滅以外の Action を無視する。
    fn apply(&mut self, action: TextInputAction) {
        use TextInputAction::{
            DeleteBackward, DeleteForward, Ime, Insert, MoveEnd, MoveHome, MoveLeft, MoveRight,
            MoveVertical, SelectAll, SetCaretHidden, SetCursor,
        };
        let collapsed = self.is_collapsed();
        let selection = self.selection();
        match action {
            Ime(event) => self.apply_ime(event),
            SetCaretHidden(hidden) => self.caret_hidden = hidden,
            _ if self.preedit.is_some() => {}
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
                self.goal_x = None;
            }
            SetCursor { index, extend } => {
                self.move_to(boundary_at_or_before(&self.text, index), extend);
            }
            MoveVertical {
                index,
                extend,
                goal_x,
            } => {
                self.move_to(boundary_at_or_before(&self.text, index), extend);
                self.goal_x = Some(goal_x);
            }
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
    text.get(..index)
        .unwrap_or_default()
        .grapheme_indices(true)
        .next_back()
        .map_or(0, |(start, _)| start)
}

fn next_boundary(text: &str, index: usize) -> usize {
    let index = boundary_at_or_before(text, index);
    text.get(index..)
        .unwrap_or_default()
        .graphemes(true)
        .next()
        .map_or(text.len(), |g| index + g.len())
}

/// 入力を Action へ変換する。`ImeEvent` はそのまま、`Key`・`Text` は編集操作へ。
///
/// `multiline` のとき Enter (Ctrl・Command なし) は改行の挿入。ArrowUp・ArrowDown と、行内の Home・End は
/// 行の折り返しを知るホストが `LineMap` で添字へ変換して送るため、ここでは `None` (Home・End は本文全体の端)。
#[must_use]
pub fn action_for(input: &Input, multiline: bool) -> Option<TextInputAction> {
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
                Key::Enter if multiline && !modifiers.command() => Some(Insert("\n".into())),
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
mod tests {
    use super::*;
    use crate::input::Modifiers;

    fn run(actions: impl IntoIterator<Item = TextInputAction>) -> TextInputState {
        let mut state = TextInputState::default();
        for action in actions {
            TextInput.reduce(&mut state, action);
        }
        state
    }

    fn insert(s: &str) -> TextInputAction {
        TextInputAction::Insert(s.into())
    }

    fn preedit(text: &str, cursor: Option<(usize, usize)>) -> TextInputAction {
        TextInputAction::Ime(ImeEvent::Preedit {
            text: text.into(),
            cursor,
        })
    }

    fn commit(text: &str) -> TextInputAction {
        TextInputAction::Ime(ImeEvent::Commit(text.into()))
    }

    fn caret(state: &TextInputState) -> (usize, usize) {
        (state.anchor, state.cursor)
    }

    fn vertical(index: usize, extend: bool, goal_x: u32) -> TextInputAction {
        TextInputAction::MoveVertical {
            index,
            extend,
            goal_x,
        }
    }

    fn at(index: usize, extend: bool) -> TextInputAction {
        TextInputAction::SetCursor { index, extend }
    }

    #[test]
    fn insert_advances_cursor_by_byte_length() {
        let state = run([insert("a"), insert("日本")]);
        assert_eq!(state.text, "a日本");
        assert_eq!(caret(&state), (7, 7));
    }

    #[test]
    fn backspace_removes_one_grapheme_cluster() {
        let family = "👨‍👩‍👧";
        let flag = "🇯🇵";
        let combined = "e\u{301}";
        for cluster in [family, flag, combined, "あ"] {
            let state = run([
                insert("x"),
                insert(cluster),
                TextInputAction::DeleteBackward,
            ]);
            assert_eq!(state.text, "x", "{cluster}");
            assert_eq!(caret(&state), (1, 1));
        }
    }

    #[test]
    fn delete_forward_removes_one_grapheme_cluster() {
        let state = run([
            insert("e\u{301}b"),
            TextInputAction::MoveHome { extend: false },
            TextInputAction::DeleteForward,
        ]);
        assert_eq!(state.text, "b");
        assert_eq!(caret(&state), (0, 0));
    }

    #[test]
    fn delete_at_the_edges_keeps_text() {
        let state = run([
            insert("ab"),
            TextInputAction::DeleteForward,
            TextInputAction::MoveHome { extend: false },
            TextInputAction::DeleteBackward,
        ]);
        assert_eq!(state.text, "ab");
        assert_eq!(caret(&state), (0, 0));
    }

    #[test]
    fn arrows_move_by_grapheme_cluster() {
        let state = run([
            insert("🇯🇵a"),
            TextInputAction::MoveLeft { extend: false },
            TextInputAction::MoveLeft { extend: false },
        ]);
        assert_eq!(caret(&state), (0, 0));
        let state = run([
            insert("🇯🇵a"),
            TextInputAction::MoveHome { extend: false },
            TextInputAction::MoveRight { extend: false },
        ]);
        assert_eq!(caret(&state), (8, 8));
    }

    #[test]
    fn shift_arrows_extend_and_plain_arrows_collapse_to_the_edge() {
        let extended = run([
            insert("abc"),
            TextInputAction::MoveLeft { extend: true },
            TextInputAction::MoveLeft { extend: true },
        ]);
        assert_eq!(caret(&extended), (3, 1));
        assert_eq!(extended.selection(), 1..3);
        let mut left = extended.clone();
        TextInput.reduce(&mut left, TextInputAction::MoveLeft { extend: false });
        assert_eq!(caret(&left), (1, 1));
        let mut right = extended;
        TextInput.reduce(&mut right, TextInputAction::MoveRight { extend: false });
        assert_eq!(caret(&right), (3, 3));
    }

    #[test]
    fn insert_and_delete_replace_the_selection() {
        let selected = run([insert("abcd"), TextInputAction::SelectAll]);
        let mut inserted = selected.clone();
        TextInput.reduce(&mut inserted, insert("X"));
        assert_eq!((inserted.text.as_str(), caret(&inserted)), ("X", (1, 1)));
        let mut deleted = selected;
        TextInput.reduce(&mut deleted, TextInputAction::DeleteBackward);
        assert_eq!((deleted.text.as_str(), caret(&deleted)), ("", (0, 0)));
    }

    #[test]
    fn set_cursor_snaps_to_a_grapheme_boundary_and_clamps() {
        let state = run([
            insert("a🇯🇵b"),
            TextInputAction::SetCursor {
                index: 3,
                extend: false,
            },
        ]);
        assert_eq!(caret(&state), (1, 1));
        let state = run([
            insert("ab"),
            TextInputAction::SetCursor {
                index: 99,
                extend: false,
            },
        ]);
        assert_eq!(caret(&state), (2, 2));
        let state = run([
            insert("abc"),
            TextInputAction::SetCursor {
                index: 0,
                extend: false,
            },
            TextInputAction::SetCursor {
                index: 2,
                extend: true,
            },
        ]);
        assert_eq!(caret(&state), (0, 2));
    }

    #[test]
    fn preedit_is_stored_and_empty_preedit_clears_it() {
        let state = run([preedit("にほ", Some((6, 6)))]);
        assert_eq!(
            state.preedit,
            Some(Preedit {
                text: "にほ".into(),
                cursor: Some((6, 6)),
            })
        );
        assert_eq!(state.text, "");
        let state = run([preedit("にほ", None), preedit("", None)]);
        assert_eq!(state.preedit, None);
    }

    #[test]
    fn commit_inserts_text_and_clears_preedit() {
        let state = run([
            insert("a"),
            preedit("にほんご", Some((12, 12))),
            preedit("", None),
            commit("日本語"),
        ]);
        assert_eq!(state.text, "a日本語");
        assert_eq!(state.preedit, None);
        assert_eq!(caret(&state), (10, 10));
    }

    #[test]
    fn commit_replaces_the_selection() {
        let state = run([
            insert("abcd"),
            TextInputAction::SetCursor {
                index: 1,
                extend: false,
            },
            TextInputAction::SetCursor {
                index: 3,
                extend: true,
            },
            preedit("に", Some((3, 3))),
            commit("二"),
        ]);
        assert_eq!(state.text, "a二d");
        assert_eq!(caret(&state), (4, 4));
    }

    #[test]
    fn empty_commit_keeps_the_selection_text() {
        let state = run([
            insert("abc"),
            TextInputAction::SelectAll,
            preedit("あ", None),
            commit(""),
        ]);
        assert_eq!(state.text, "abc");
        assert_eq!(state.preedit, None);
        assert_eq!(caret(&state), (0, 3));
    }

    #[test]
    fn disabled_discards_the_preedit() {
        let state = run([
            TextInputAction::Ime(ImeEvent::Enabled),
            preedit("あ", Some((3, 3))),
            TextInputAction::Ime(ImeEvent::Disabled),
        ]);
        assert_eq!(state.preedit, None);
        assert!(!state.ime_enabled);
        assert_eq!(state.text, "");
    }

    #[test]
    fn editing_actions_are_ignored_while_preediting() {
        let base = run([insert("abc"), preedit("あ", Some((3, 3)))]);
        for action in [
            insert("x"),
            TextInputAction::DeleteBackward,
            TextInputAction::DeleteForward,
            TextInputAction::MoveLeft { extend: false },
            TextInputAction::MoveRight { extend: true },
            TextInputAction::MoveHome { extend: false },
            TextInputAction::MoveEnd { extend: false },
            TextInputAction::SelectAll,
            TextInputAction::SetCursor {
                index: 0,
                extend: false,
            },
            vertical(0, false, 64),
        ] {
            let mut state = base.clone();
            TextInput.reduce(&mut state, action.clone());
            assert_eq!(state, base, "{action:?}");
        }
    }

    #[test]
    fn caret_hidden_toggles_while_preediting() {
        let mut state = run([insert("a"), preedit("あ", Some((3, 3)))]);
        TextInput.reduce(&mut state, TextInputAction::SetCaretHidden(true));
        assert!(state.caret_hidden);
        assert!(state.preedit.is_some());
        TextInput.reduce(&mut state, TextInputAction::SetCaretHidden(false));
        assert!(!state.caret_hidden);
    }

    #[test]
    fn with_text_puts_the_cursor_at_the_end() {
        let state = TextInputState::with_text("a日");
        assert_eq!(caret(&state), (4, 4));
        assert_eq!(state.preedit, None);
    }

    #[test]
    fn selected_text_is_the_selection() {
        let state = run([
            insert("a日b"),
            TextInputAction::SetCursor {
                index: 1,
                extend: false,
            },
            TextInputAction::SetCursor {
                index: 4,
                extend: true,
            },
        ]);
        assert_eq!(state.selected_text(), "日");
    }

    #[test]
    fn composition_without_preedit_is_the_text() {
        let state = run([insert("ab"), TextInputAction::MoveLeft { extend: false }]);
        assert_eq!(
            state.composition(),
            Composition {
                text: "ab".into(),
                preedit: None,
                emphasis: None,
                caret: Some(1),
            }
        );
    }

    #[test]
    fn composition_inserts_preedit_at_the_cursor() {
        let state = run([
            insert("ab"),
            TextInputAction::MoveLeft { extend: false },
            preedit("にほ", Some((3, 6))),
        ]);
        let composition = state.composition();
        assert_eq!(composition.text, "aにほb");
        assert_eq!(composition.preedit, Some(1..7));
        assert_eq!(composition.emphasis, Some(4..7));
        assert_eq!(composition.caret, Some(7));
        assert_eq!(composition.ime_anchor(), 7);
    }

    #[test]
    fn composition_replaces_the_selection_and_hides_the_caret_for_none() {
        let state = run([
            insert("abc"),
            TextInputAction::SelectAll,
            preedit("に", None),
        ]);
        let composition = state.composition();
        assert_eq!(composition.text, "に");
        assert_eq!(composition.preedit, Some(0..3));
        assert_eq!(composition.emphasis, None);
        assert_eq!(composition.caret, None);
        assert_eq!(composition.ime_anchor(), 0);
    }

    #[test]
    fn composition_snaps_invalid_preedit_offsets_to_char_boundaries() {
        let state = run([preedit("にほ", Some((1, 99)))]);
        let composition = state.composition();
        assert_eq!(composition.preedit, Some(0..6));
        assert_eq!(composition.emphasis, Some(0..6));
        assert_eq!(composition.caret, Some(6));
    }

    #[test]
    fn action_for_table() {
        let none = Modifiers::default();
        let shift = Modifiers {
            shift: true,
            ..none
        };
        let command = if cfg!(target_os = "macos") {
            Modifiers { logo: true, ..none }
        } else {
            Modifiers { ctrl: true, ..none }
        };
        let key = |key, modifiers| Input::Key { key, modifiers };
        let table = [
            (
                key(Key::ArrowLeft, none),
                Some(TextInputAction::MoveLeft { extend: false }),
            ),
            (
                key(Key::ArrowRight, shift),
                Some(TextInputAction::MoveRight { extend: true }),
            ),
            (
                key(Key::Home, none),
                Some(TextInputAction::MoveHome { extend: false }),
            ),
            (
                key(Key::End, shift),
                Some(TextInputAction::MoveEnd { extend: true }),
            ),
            (
                key(Key::Backspace, none),
                Some(TextInputAction::DeleteBackward),
            ),
            (key(Key::Delete, none), Some(TextInputAction::DeleteForward)),
            (
                key(Key::Character('a'), command),
                Some(TextInputAction::SelectAll),
            ),
            (key(Key::Character('a'), none), None),
            (key(Key::Enter, none), None),
            (Input::Text("あ".into()), Some(insert("あ"))),
            (
                Input::Ime(ImeEvent::Commit("日".into())),
                Some(commit("日")),
            ),
            (Input::Focus(true), None),
        ];
        for (input, expected) in table {
            assert_eq!(action_for(&input, false), expected, "{input:?}");
        }
    }

    #[test]
    fn input_sequence_for_japanese_composition() {
        let inputs = [
            Input::Ime(ImeEvent::Enabled),
            Input::Text("a".into()),
            Input::Ime(ImeEvent::Preedit {
                text: "に".into(),
                cursor: Some((3, 3)),
            }),
            Input::Ime(ImeEvent::Preedit {
                text: "にほ".into(),
                cursor: Some((6, 6)),
            }),
            Input::Key {
                key: Key::Backspace,
                modifiers: Modifiers::default(),
            },
            Input::Ime(ImeEvent::Preedit {
                text: String::new(),
                cursor: None,
            }),
            Input::Ime(ImeEvent::Commit("日本".into())),
            Input::Key {
                key: Key::Backspace,
                modifiers: Modifiers::default(),
            },
        ];
        let state = run(inputs.iter().filter_map(|input| action_for(input, false)));
        assert_eq!(state.text, "a日");
        assert_eq!(state.preedit, None);
        assert!(state.ime_enabled);
    }

    #[test]
    fn move_vertical_moves_the_cursor_and_stores_the_goal() {
        let state = run([insert("ab\ncd"), vertical(1, false, 640)]);
        assert_eq!(caret(&state), (1, 1));
        assert_eq!(state.goal_x, Some(640));
    }

    #[test]
    fn move_vertical_extends_from_the_anchor() {
        let state = run([insert("ab\ncd"), at(1, false), vertical(4, true, 64)]);
        assert_eq!(caret(&state), (1, 4));
        assert_eq!(state.goal_x, Some(64));
    }

    #[test]
    fn move_vertical_snaps_to_a_grapheme_boundary_and_clamps() {
        let state = run([insert("a🇯🇵\nb"), vertical(3, false, 0)]);
        assert_eq!(caret(&state), (1, 1));
        let state = run([insert("ab"), vertical(99, false, 0)]);
        assert_eq!(caret(&state), (2, 2));
    }

    #[test]
    fn move_vertical_twice_keeps_the_latest_goal() {
        let state = run([
            insert("a\nb\nc"),
            vertical(2, false, 100),
            vertical(4, false, 100),
        ]);
        assert_eq!((caret(&state), state.goal_x), ((4, 4), Some(100)));
    }

    #[test]
    fn other_cursor_changes_clear_the_goal() {
        let actions = [
            insert("x"),
            TextInputAction::DeleteBackward,
            TextInputAction::DeleteForward,
            TextInputAction::MoveLeft { extend: false },
            TextInputAction::MoveRight { extend: true },
            TextInputAction::MoveHome { extend: false },
            TextInputAction::MoveEnd { extend: false },
            TextInputAction::SelectAll,
            at(0, false),
            commit("あ"),
        ];
        for action in actions {
            let mut state = run([insert("abc\ndef"), vertical(1, false, 64)]);
            assert_eq!(state.goal_x, Some(64));
            TextInput.reduce(&mut state, action.clone());
            assert_eq!(state.goal_x, None, "{action:?}");
        }
    }

    #[test]
    fn blink_and_preedit_keep_the_goal() {
        let mut state = run([insert("abc"), vertical(1, false, 64)]);
        for action in [
            TextInputAction::SetCaretHidden(true),
            TextInputAction::Ime(ImeEvent::Enabled),
            preedit("あ", None),
        ] {
            TextInput.reduce(&mut state, action);
        }
        assert_eq!(state.goal_x, Some(64));
    }

    #[test]
    fn goal_conversion_table() {
        for (px, goal) in [
            (0.0, 0),
            (10.5, 672),
            (0.01, 1),
            (-3.0, 0),
            (f32::NAN, 0),
            (f32::INFINITY, u32::MAX),
        ] {
            assert_eq!(goal_from_px(px), goal, "{px}");
        }
        assert!((px_from_goal(672) - 10.5).abs() < f32::EPSILON);
        assert!(px_from_goal(0).abs() < f32::EPSILON);
    }

    #[test]
    fn action_for_multiline_table() {
        let none = Modifiers::default();
        let shift = Modifiers {
            shift: true,
            ..none
        };
        let command = if cfg!(target_os = "macos") {
            Modifiers { logo: true, ..none }
        } else {
            Modifiers { ctrl: true, ..none }
        };
        let key = |key, modifiers| Input::Key { key, modifiers };
        let table = [
            (key(Key::Enter, none), true, Some(insert("\n"))),
            (key(Key::Enter, shift), true, Some(insert("\n"))),
            (key(Key::Enter, command), true, None),
            (key(Key::Enter, none), false, None),
            (key(Key::ArrowUp, none), true, None),
            (key(Key::ArrowDown, shift), true, None),
            (
                key(Key::Home, none),
                true,
                Some(TextInputAction::MoveHome { extend: false }),
            ),
            (Input::Text("あ".into()), true, Some(insert("あ"))),
        ];
        for (input, multiline, expected) in table {
            assert_eq!(
                action_for(&input, multiline),
                expected,
                "{input:?} {multiline}"
            );
        }
    }
}
