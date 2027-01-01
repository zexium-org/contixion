use super::*;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Preedit {
    pub text: String,
    pub cursor: Option<(usize, usize)>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TextInputState {
    pub text: String,
    pub anchor: usize,
    pub cursor: usize,
    pub preedit: Option<Preedit>,
    pub ime_enabled: bool,
    pub caret_hidden: bool,
    /// Target x for vertical movement in `GOAL_X_PER_PX` units; other moves and edits reset it.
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
    MoveVertical {
        index: usize,
        extend: bool,
        goal_x: u32,
    },
    Ime(ImeEvent),
    SetCaretHidden(bool),
}

const GOAL_X_PER_PX: f32 = 64.0;

#[must_use]
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "`as` float-to-int saturates; negative and NaN become 0"
)]
pub fn goal_from_px(px: f32) -> u32 {
    (px * GOAL_X_PER_PX).round() as u32
}

#[must_use]
#[expect(
    clippy::cast_precision_loss,
    reason = "argument is at most 2^24, exact in f32"
)]
pub const fn px_from_goal(goal: u32) -> f32 {
    goal as f32 / GOAL_X_PER_PX
}

/// Displayed text, with the preedit replacing the selection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Composition {
    pub text: String,
    pub preedit: Option<Range<usize>>,
    pub emphasis: Option<Range<usize>>,
    pub caret: Option<usize>,
}

impl Composition {
    #[must_use]
    pub fn ime_anchor(&self) -> usize {
        self.caret
            .or_else(|| self.preedit.as_ref().map(|r| r.start))
            .unwrap_or(0)
    }
}

impl TextInputState {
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

    /// While composing, the IME owns input, so only IME and blink actions apply.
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
