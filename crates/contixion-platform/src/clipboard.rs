//! クリップボード操作 (コピー・切り取り・貼り付け)。

use contixion_input::{Input, Key, TextInputAction, TextInputState};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClipboardCommand {
    Copy,
    Cut,
    Paste,
}

/// テキストの読み書き。OS 実装は `SystemClipboard`。
pub trait ClipboardBackend {
    fn get(&mut self) -> Option<String>;
    fn set(&mut self, text: &str);
}

pub struct SystemClipboard(arboard::Clipboard);

impl SystemClipboard {
    pub fn new() -> Option<Self> {
        arboard::Clipboard::new().ok().map(Self)
    }
}

impl ClipboardBackend for SystemClipboard {
    fn get(&mut self) -> Option<String> {
        self.0.get_text().ok()
    }

    fn set(&mut self, text: &str) {
        let _ = self.0.set_text(text);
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
pub fn run_command(
    command: ClipboardCommand,
    state: &TextInputState,
    clipboard: &mut impl ClipboardBackend,
    multiline: bool,
) -> Vec<TextInputAction> {
    if state.preedit.is_some() {
        return Vec::new();
    }
    let selected = state.selected_text();
    match command {
        ClipboardCommand::Copy => {
            if !selected.is_empty() {
                clipboard.set(selected);
            }
            Vec::new()
        }
        ClipboardCommand::Cut => {
            if selected.is_empty() {
                return Vec::new();
            }
            clipboard.set(selected);
            vec![TextInputAction::DeleteBackward]
        }
        ClipboardCommand::Paste => clipboard
            .get()
            .map(|text| sanitize_paste(&text, multiline))
            .filter(|text| !text.is_empty())
            .map(TextInputAction::Insert)
            .into_iter()
            .collect(),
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
        fn get(&mut self) -> Option<String> {
            self.0.clone()
        }

        fn set(&mut self, text: &str) {
            self.0 = Some(text.to_owned());
        }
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
        let actions = run_command(ClipboardCommand::Copy, &state, &mut clipboard, false);
        apply(&mut state, actions);
        assert_eq!(clipboard.0.as_deref(), Some("日"));
        assert_eq!(state.text, "a日b");
    }

    #[test]
    fn copy_without_selection_keeps_the_clipboard() {
        let state = selected("ab", 1, 1);
        let mut clipboard = Memory(Some("old".into()));
        run_command(ClipboardCommand::Copy, &state, &mut clipboard, false);
        assert_eq!(clipboard.0.as_deref(), Some("old"));
    }

    #[test]
    fn cut_writes_the_selection_and_deletes_it() {
        let mut state = selected("a日b", 1, 4);
        let mut clipboard = Memory::default();
        let actions = run_command(ClipboardCommand::Cut, &state, &mut clipboard, false);
        apply(&mut state, actions);
        assert_eq!(clipboard.0.as_deref(), Some("日"));
        assert_eq!(state.text, "ab");
        assert_eq!((state.anchor, state.cursor), (1, 1));
    }

    #[test]
    fn cut_without_selection_changes_nothing() {
        let mut state = selected("ab", 2, 2);
        let mut clipboard = Memory::default();
        let actions = run_command(ClipboardCommand::Cut, &state, &mut clipboard, false);
        apply(&mut state, actions);
        assert_eq!(state.text, "ab");
        assert_eq!(clipboard.0, None);
    }

    #[test]
    fn paste_replaces_the_selection_with_sanitized_text() {
        let mut state = selected("abcd", 1, 3);
        let mut clipboard = Memory(Some("x\r\ny\u{7}z".into()));
        let actions = run_command(ClipboardCommand::Paste, &state, &mut clipboard, false);
        apply(&mut state, actions);
        assert_eq!(state.text, "ax  yzd");
        assert_eq!((state.anchor, state.cursor), (6, 6));
    }

    #[test]
    fn multiline_paste_keeps_line_feeds_and_drops_carriage_returns() {
        let mut state = selected("", 0, 0);
        let mut clipboard = Memory(Some("x\r\ny\u{7}z".into()));
        let actions = run_command(ClipboardCommand::Paste, &state, &mut clipboard, true);
        apply(&mut state, actions);
        assert_eq!(state.text, "x\nyz");
    }

    #[test]
    fn paste_of_empty_clipboard_changes_nothing() {
        let state = selected("ab", 0, 2);
        let mut clipboard = Memory(Some("\u{7}".into()));
        assert_eq!(
            run_command(ClipboardCommand::Paste, &state, &mut clipboard, false),
            Vec::new()
        );
        assert_eq!(
            run_command(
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
        for command in [
            ClipboardCommand::Copy,
            ClipboardCommand::Cut,
            ClipboardCommand::Paste,
        ] {
            assert_eq!(
                run_command(command, &state, &mut clipboard, false),
                Vec::new()
            );
        }
        assert_eq!(clipboard.0.as_deref(), Some("v"));
    }
}
