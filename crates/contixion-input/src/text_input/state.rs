use super::*;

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
    pub(super) fn apply(&mut self, action: TextInputAction) {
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
