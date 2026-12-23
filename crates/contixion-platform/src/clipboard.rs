//! クリップボード操作 (コピー・切り取り・貼り付け)。

use contixion_input::{Input, Key, TextInputAction, TextInputState};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClipboardCommand {
    Copy,
    Cut,
    Paste,
}

/// クリップボードの読み書きの失敗。バックエンドのメッセージを保持する。
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("clipboard: {0}")]
pub struct ClipboardError(pub String);

impl From<arboard::Error> for ClipboardError {
    fn from(error: arboard::Error) -> Self {
        Self(error.to_string())
    }
}

/// テキストの読み書き。OS 実装は `SystemClipboard`。
pub trait ClipboardBackend {
    /// # Errors
    ///
    /// 読み取りに失敗した場合 `ClipboardError` を返す。
    /// クリップボードが空・テキストでない場合は `Ok(None)`。
    fn get(&mut self) -> Result<Option<String>, ClipboardError>;
    /// # Errors
    ///
    /// 書き込みに失敗した場合 `ClipboardError` を返す。
    fn set(&mut self, text: &str) -> Result<(), ClipboardError>;
}

pub struct SystemClipboard(arboard::Clipboard);

impl SystemClipboard {
    /// # Errors
    ///
    /// OS のクリップボードへ接続できない場合 `ClipboardError` を返す。
    pub fn new() -> Result<Self, ClipboardError> {
        Ok(Self(arboard::Clipboard::new()?))
    }
}

impl ClipboardBackend for SystemClipboard {
    fn get(&mut self) -> Result<Option<String>, ClipboardError> {
        match self.0.get_text() {
            Ok(text) => Ok(Some(text)),
            // 空・テキストでない内容は失敗ではなく「貼るものがない」。
            Err(arboard::Error::ContentNotAvailable) => Ok(None),
            Err(error) => Err(error.into()),
        }
    }

    fn set(&mut self, text: &str) -> Result<(), ClipboardError> {
        Ok(self.0.set_text(text)?)
    }
}

/// `command` キー + C / X / V。
#[must_use]
pub const fn clipboard_command(input: &Input) -> Option<ClipboardCommand> {
    let Input::Key {
        key: Key::Character(c),
        modifiers,
    } = input
    else {
        return None;
    };
    if !modifiers.command() {
        return None;
    }
    match c {
        'c' => Some(ClipboardCommand::Copy),
        'x' => Some(ClipboardCommand::Cut),
        'v' => Some(ClipboardCommand::Paste),
        _ => None,
    }
}

/// 貼り付ける文字列。`multiline` なら `\n` を保ち `\r` を削除し、そうでなければ改行を空白へ置く。他の制御文字は削除する。
#[must_use]
fn sanitize_paste(text: &str, multiline: bool) -> String {
    text.chars()
        .filter_map(|c| match c {
            '\n' if multiline => Some('\n'),
            '\r' if multiline => None,
            '\r' | '\n' => Some(' '),
            c if c.is_control() => None,
            c => Some(c),
        })
        .collect()
}

/// コマンドを実行し、`TextInputState` へ適用する Action を返す。
/// プリエディット中は IME が入力を所有するため何もしない。
///
/// # Errors
///
/// クリップボードの読み書きに失敗した場合 `ClipboardError` を返す。
/// `Cut` は書き込みに成功したときだけ削除 Action を返す。
/// 失敗時に選択範囲を消してデータを失うことはない。
pub fn run_command(
    command: ClipboardCommand,
    state: &TextInputState,
    clipboard: &mut impl ClipboardBackend,
    multiline: bool,
) -> Result<Vec<TextInputAction>, ClipboardError> {
    if state.preedit.is_some() {
        return Ok(Vec::new());
    }
    let selected = state.selected_text();
    match command {
        ClipboardCommand::Copy => {
            if !selected.is_empty() {
                clipboard.set(selected)?;
            }
            Ok(Vec::new())
        }
        ClipboardCommand::Cut => {
            if selected.is_empty() {
                return Ok(Vec::new());
            }
            clipboard.set(selected)?;
            Ok(vec![TextInputAction::DeleteBackward])
        }
        ClipboardCommand::Paste => Ok(clipboard
            .get()?
            .map(|text| sanitize_paste(&text, multiline))
            .filter(|text| !text.is_empty())
            .map(TextInputAction::Insert)
            .into_iter()
            .collect()),
    }
}

#[cfg(test)]
mod tests {
    use contixion_core::Reducer;

    use super::*;
    use contixion_input::{Modifiers, Preedit, TextInput};

    #[derive(Default)]
    struct Memory(Option<String>);

    impl ClipboardBackend for Memory {
        fn get(&mut self) -> Result<Option<String>, ClipboardError> {
            Ok(self.0.clone())
        }

        fn set(&mut self, text: &str) -> Result<(), ClipboardError> {
            self.0 = Some(text.to_owned());
            Ok(())
        }
    }

    struct Failing;

    impl ClipboardBackend for Failing {
        fn get(&mut self) -> Result<Option<String>, ClipboardError> {
            Err(ClipboardError("read failed".into()))
        }

        fn set(&mut self, _text: &str) -> Result<(), ClipboardError> {
            Err(ClipboardError("write failed".into()))
        }
    }

    fn command(
        command: ClipboardCommand,
        state: &TextInputState,
        clipboard: &mut impl ClipboardBackend,
        multiline: bool,
    ) -> Vec<TextInputAction> {
        run_command(command, state, clipboard, multiline).expect("clipboard")
    }

    fn command_key() -> Modifiers {
        if cfg!(target_os = "macos") {
            Modifiers {
                logo: true,
                ..Modifiers::default()
            }
        } else {
            Modifiers {
                ctrl: true,
                ..Modifiers::default()
            }
        }
    }

    fn selected(text: &str, anchor: usize, cursor: usize) -> TextInputState {
        TextInputState {
            text: text.into(),
            anchor,
            cursor,
            ..TextInputState::default()
        }
    }

    fn apply(state: &mut TextInputState, actions: Vec<TextInputAction>) {
        for action in actions {
            TextInput.reduce(state, action);
        }
    }

    #[test]
    fn command_table() {
        let key = |c, modifiers| Input::Key {
            key: Key::Character(c),
            modifiers,
        };
        let none = Modifiers::default();
        assert_eq!(
            clipboard_command(&key('c', command_key())),
            Some(ClipboardCommand::Copy)
        );
        assert_eq!(
            clipboard_command(&key('x', command_key())),
            Some(ClipboardCommand::Cut)
        );
        assert_eq!(
            clipboard_command(&key('v', command_key())),
            Some(ClipboardCommand::Paste)
        );
        assert_eq!(clipboard_command(&key('c', none)), None);
        assert_eq!(clipboard_command(&key('a', command_key())), None);
        assert_eq!(clipboard_command(&Input::Text("c".into())), None);
    }

    #[test]
    fn copy_writes_the_selection_and_keeps_the_text() {
        let mut state = selected("a日b", 1, 4);
        let mut clipboard = Memory::default();
        let actions = command(ClipboardCommand::Copy, &state, &mut clipboard, false);
        apply(&mut state, actions);
        assert_eq!(clipboard.0.as_deref(), Some("日"));
        assert_eq!(state.text, "a日b");
    }

    #[test]
    fn copy_without_selection_keeps_the_clipboard() {
        let state = selected("ab", 1, 1);
        let mut clipboard = Memory(Some("old".into()));
        command(ClipboardCommand::Copy, &state, &mut clipboard, false);
        assert_eq!(clipboard.0.as_deref(), Some("old"));
    }

    #[test]
    fn cut_writes_the_selection_and_deletes_it() {
        let mut state = selected("a日b", 1, 4);
        let mut clipboard = Memory::default();
        let actions = command(ClipboardCommand::Cut, &state, &mut clipboard, false);
        apply(&mut state, actions);
        assert_eq!(clipboard.0.as_deref(), Some("日"));
        assert_eq!(state.text, "ab");
        assert_eq!((state.anchor, state.cursor), (1, 1));
    }

    #[test]
    fn cut_without_selection_changes_nothing() {
        let mut state = selected("ab", 2, 2);
        let mut clipboard = Memory::default();
        let actions = command(ClipboardCommand::Cut, &state, &mut clipboard, false);
        apply(&mut state, actions);
        assert_eq!(state.text, "ab");
        assert_eq!(clipboard.0, None);
    }

    #[test]
    fn paste_replaces_the_selection_with_sanitized_text() {
        let mut state = selected("abcd", 1, 3);
        let mut clipboard = Memory(Some("x\r\ny\u{7}z".into()));
        let actions = command(ClipboardCommand::Paste, &state, &mut clipboard, false);
        apply(&mut state, actions);
        assert_eq!(state.text, "ax  yzd");
        assert_eq!((state.anchor, state.cursor), (6, 6));
    }

    #[test]
    fn multiline_paste_keeps_line_feeds_and_drops_carriage_returns() {
        let mut state = selected("", 0, 0);
        let mut clipboard = Memory(Some("x\r\ny\u{7}z".into()));
        let actions = command(ClipboardCommand::Paste, &state, &mut clipboard, true);
        apply(&mut state, actions);
        assert_eq!(state.text, "x\nyz");
    }

    #[test]
    fn paste_of_empty_clipboard_changes_nothing() {
        let state = selected("ab", 0, 2);
        let mut clipboard = Memory(Some("\u{7}".into()));
        assert_eq!(
            command(ClipboardCommand::Paste, &state, &mut clipboard, false),
            Vec::new()
        );
        assert_eq!(
            command(
                ClipboardCommand::Paste,
                &state,
                &mut Memory::default(),
                false
            ),
            Vec::new()
        );
    }

    #[test]
    fn commands_are_ignored_while_preediting() {
        let mut state = selected("ab", 0, 2);
        state.preedit = Some(Preedit {
            text: "あ".into(),
            cursor: None,
        });
        let mut clipboard = Memory(Some("v".into()));
        for cmd in [
            ClipboardCommand::Copy,
            ClipboardCommand::Cut,
            ClipboardCommand::Paste,
        ] {
            assert_eq!(command(cmd, &state, &mut clipboard, false), Vec::new());
        }
        assert_eq!(clipboard.0.as_deref(), Some("v"));
    }

    #[test]
    fn failed_cut_keeps_the_selection() {
        let state = selected("a日b", 1, 4);
        assert!(run_command(ClipboardCommand::Cut, &state, &mut Failing, false).is_err());
        // 削除 Action は返らないため、適用してもテキストは失われない。
        assert_eq!(state.text, "a日b");
    }

    #[test]
    fn failed_copy_and_paste_report_errors() {
        let state = selected("ab", 0, 2);
        assert!(run_command(ClipboardCommand::Copy, &state, &mut Failing, false).is_err());
        assert!(run_command(ClipboardCommand::Paste, &state, &mut Failing, false).is_err());
    }
}
