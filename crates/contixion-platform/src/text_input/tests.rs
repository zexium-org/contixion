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

#[test]
fn insert_advances_cursor_by_byte_length() {
    let state = run([insert("a"), insert("\u{65e5}\u{672c}")]);
    assert_eq!(state.text, "a\u{65e5}\u{672c}");
    assert_eq!(caret(&state), (7, 7));
}

#[test]
fn backspace_removes_one_grapheme_cluster() {
    let family = "👨‍👩‍👧";
    let flag = "🇯🇵";
    let combined = "e\u{301}";
    for cluster in [family, flag, combined, "\u{3042}"] {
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
    let state = run([preedit("\u{306b}\u{307b}", Some((6, 6)))]);
    assert_eq!(
        state.preedit,
        Some(Preedit {
            text: "\u{306b}\u{307b}".into(),
            cursor: Some((6, 6)),
        })
    );
    assert_eq!(state.text, "");
    let state = run([preedit("\u{306b}\u{307b}", None), preedit("", None)]);
    assert_eq!(state.preedit, None);
}

#[test]
fn commit_inserts_text_and_clears_preedit() {
    let state = run([
        insert("a"),
        preedit("\u{306b}\u{307b}\u{3093}\u{3054}", Some((12, 12))),
        preedit("", None),
        commit("\u{65e5}\u{672c}\u{8a9e}"),
    ]);
    assert_eq!(state.text, "a\u{65e5}\u{672c}\u{8a9e}");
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
        preedit("\u{306b}", Some((3, 3))),
        commit("\u{4e8c}"),
    ]);
    assert_eq!(state.text, "a\u{4e8c}d");
    assert_eq!(caret(&state), (4, 4));
}

#[test]
fn empty_commit_keeps_the_selection_text() {
    let state = run([
        insert("abc"),
        TextInputAction::SelectAll,
        preedit("\u{3042}", None),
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
        preedit("\u{3042}", Some((3, 3))),
        TextInputAction::Ime(ImeEvent::Disabled),
    ]);
    assert_eq!(state.preedit, None);
    assert!(!state.ime_enabled);
    assert_eq!(state.text, "");
}

#[test]
fn editing_actions_are_ignored_while_preediting() {
    let base = run([insert("abc"), preedit("\u{3042}", Some((3, 3)))]);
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
    ] {
        let mut state = base.clone();
        TextInput.reduce(&mut state, action.clone());
        assert_eq!(state, base, "{action:?}");
    }
}

#[test]
fn selected_text_is_the_selection() {
    let state = run([
        insert("a\u{65e5}b"),
        TextInputAction::SetCursor {
            index: 1,
            extend: false,
        },
        TextInputAction::SetCursor {
            index: 4,
            extend: true,
        },
    ]);
    assert_eq!(state.selected_text(), "\u{65e5}");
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
        preedit("\u{306b}\u{307b}", Some((3, 6))),
    ]);
    let composition = state.composition();
    assert_eq!(composition.text, "a\u{306b}\u{307b}b");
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
        preedit("\u{306b}", None),
    ]);
    let composition = state.composition();
    assert_eq!(composition.text, "\u{306b}");
    assert_eq!(composition.preedit, Some(0..3));
    assert_eq!(composition.emphasis, None);
    assert_eq!(composition.caret, None);
    assert_eq!(composition.ime_anchor(), 0);
}

#[test]
fn composition_snaps_invalid_preedit_offsets_to_char_boundaries() {
    let state = run([preedit("\u{306b}\u{307b}", Some((1, 99)))]);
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
        (Input::Text("\u{3042}".into()), Some(insert("\u{3042}"))),
        (
            Input::Ime(ImeEvent::Commit("\u{65e5}".into())),
            Some(commit("\u{65e5}")),
        ),
        (Input::Focus(true), None),
    ];
    for (input, expected) in table {
        assert_eq!(action_for(&input), expected, "{input:?}");
    }
}

#[test]
fn input_sequence_for_japanese_composition() {
    let inputs = [
        Input::Ime(ImeEvent::Enabled),
        Input::Text("a".into()),
        Input::Ime(ImeEvent::Preedit {
            text: "\u{306b}".into(),
            cursor: Some((3, 3)),
        }),
        Input::Ime(ImeEvent::Preedit {
            text: "\u{306b}\u{307b}".into(),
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
        Input::Ime(ImeEvent::Commit("\u{65e5}\u{672c}".into())),
        Input::Key {
            key: Key::Backspace,
            modifiers: Modifiers::default(),
        },
    ];
    let state = run(inputs.iter().filter_map(action_for));
    assert_eq!(state.text, "a\u{65e5}");
    assert_eq!(state.preedit, None);
    assert!(state.ime_enabled);
}
