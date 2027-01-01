use super::*;
use crate::input::Modifiers;

#[test]
fn caret_hidden_toggles_while_preediting() {
    let mut state = run([insert("a"), preedit("\u{3042}", Some((3, 3)))]);
    TextInput.reduce(&mut state, TextInputAction::SetCaretHidden(true));
    assert!(state.caret_hidden);
    assert!(state.preedit.is_some());
    TextInput.reduce(&mut state, TextInputAction::SetCaretHidden(false));
    assert!(!state.caret_hidden);
}

#[test]
fn with_text_puts_the_cursor_at_the_end() {
    let state = TextInputState::with_text("a\u{65e5}");
    assert_eq!(caret(&state), (4, 4));
    assert_eq!(state.preedit, None);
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
        assert_eq!(action_for(&input, false), expected, "{input:?}");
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
    let state = run(inputs.iter().filter_map(|input| action_for(input, false)));
    assert_eq!(state.text, "a\u{65e5}");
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
        commit("\u{3042}"),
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
        preedit("\u{3042}", None),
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
        (
            Input::Text("\u{3042}".into()),
            true,
            Some(insert("\u{3042}")),
        ),
    ];
    for (input, multiline, expected) in table {
        assert_eq!(
            action_for(&input, multiline),
            expected,
            "{input:?} {multiline}"
        );
    }
}
