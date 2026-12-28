use accesskit::Role;
use contixion_core::Reducer;
use contixion_input::{Key, TextInputAction};

use super::action::{TagField, TagFieldAction};
use super::state::TagFieldState;

fn type_text(state: &mut TagFieldState, text: &str) {
    TagField.reduce(
        state,
        TagFieldAction::Input(TextInputAction::Insert(text.to_owned())),
    );
}

fn labels(state: &TagFieldState) -> Vec<&str> {
    state
        .tags
        .items
        .iter()
        .map(|tag| tag.label.as_str())
        .collect()
}

#[test]
fn commit_adds_trimmed_tag_and_clears_input() {
    let mut state = TagFieldState::new();
    type_text(&mut state, "  rust ");
    TagField.reduce(&mut state, TagFieldAction::Commit);
    assert_eq!(labels(&state), ["rust"]);
    assert_eq!(state.input.text, "");
}

#[test]
fn commit_ignores_blank_and_duplicate() {
    let mut state = TagFieldState::new().with_tag("rust");
    type_text(&mut state, "   ");
    TagField.reduce(&mut state, TagFieldAction::Commit);
    type_text(&mut state, "rust");
    TagField.reduce(&mut state, TagFieldAction::Commit);
    assert_eq!(labels(&state), ["rust"]);
}

#[test]
fn backspace_on_empty_input_removes_last_tag() {
    let mut state = TagFieldState::new().with_tag("a").with_tag("b");
    TagField.reduce(&mut state, TagFieldAction::DeleteBackward);
    assert_eq!(labels(&state), ["a"]);
}

#[test]
fn backspace_with_input_edits_input_only() {
    let mut state = TagFieldState::new().with_tag("a");
    type_text(&mut state, "xy");
    TagField.reduce(&mut state, TagFieldAction::DeleteBackward);
    assert_eq!(
        (labels(&state), state.input.text.as_str()),
        (vec!["a"], "x")
    );
}

#[test]
fn disabled_ignores_everything_but_enable() {
    let mut state = TagFieldState::new().with_tag("a");
    TagField.reduce(&mut state, TagFieldAction::SetDisabled(true));
    type_text(&mut state, "b");
    TagField.reduce(&mut state, TagFieldAction::Commit);
    TagField.reduce(&mut state, TagFieldAction::DeleteBackward);
    assert_eq!(labels(&state), ["a"]);
    assert_eq!(state.input.text, "");
    TagField.reduce(&mut state, TagFieldAction::SetDisabled(false));
    type_text(&mut state, "b");
    assert_eq!(state.input.text, "b");
}

#[test]
fn input_opens_suggestions_and_dismiss_closes() {
    let mut state = TagFieldState::new().with_suggestion("rust");
    assert_eq!(state.role(), Role::ComboBox);
    type_text(&mut state, "r");
    assert!(state.open && state.aria_expanded());
    TagField.reduce(&mut state, TagFieldAction::Dismiss);
    assert!(!state.open);
}

#[test]
fn navigate_opens_then_moves_without_wrapping() {
    let mut state = TagFieldState::new()
        .with_suggestion("a")
        .with_suggestion("b");
    TagField.reduce(&mut state, TagFieldAction::NavigatePrevious);
    assert!(!state.open);
    TagField.reduce(&mut state, TagFieldAction::NavigateNext);
    assert!(state.open);
    TagField.reduce(&mut state, TagFieldAction::NavigateNext);
    assert_eq!(state.focused_suggestion, Some(0));
    TagField.reduce(&mut state, TagFieldAction::Key(Key::ArrowDown));
    TagField.reduce(&mut state, TagFieldAction::Key(Key::ArrowDown));
    assert_eq!(state.focused_suggestion, Some(1));
}

#[test]
fn select_suggestion_adds_tag_and_closes() {
    let mut state = TagFieldState::new()
        .with_tag("a")
        .with_suggestion("a")
        .with_suggestion("b");
    type_text(&mut state, "b");
    // 添字は並んでいる候補の中の位置。入力 "b" で並ぶのは "b" だけ。
    assert_eq!(state.matches(), [1]);
    TagField.reduce(&mut state, TagFieldAction::SelectSuggestion(0));
    assert_eq!(labels(&state), ["a", "b"]);
    assert_eq!(state.input.text, "");
    assert!(!state.open);
    // 両方タグになったので候補は残らない。
    assert!(state.matches().is_empty());
    TagField.reduce(&mut state, TagFieldAction::SelectSuggestion(0));
    assert_eq!(labels(&state), ["a", "b"]);
}

#[test]
fn suggestions_filter_by_input_and_exclude_tags() {
    let mut state = TagFieldState::new()
        .with_tag("Rust")
        .with_suggestion("Rust")
        .with_suggestion("Ruby")
        .with_suggestion("Go");
    // 入力が空なら、タグ済みを除く全部。
    assert_eq!(state.matches(), [1, 2]);
    type_text(&mut state, "ru");
    assert_eq!(state.matches(), [1]);
    // 移動と Enter は絞り込んだ候補だけを対象にする。
    TagField.reduce(&mut state, TagFieldAction::NavigateNext);
    assert_eq!(state.focused_suggestion, Some(0));
    TagField.reduce(&mut state, TagFieldAction::NavigateNext);
    assert_eq!(state.focused_suggestion, Some(0));
    TagField.reduce(&mut state, TagFieldAction::Key(Key::Enter));
    assert_eq!(labels(&state), ["Rust", "Ruby"]);
}

#[test]
fn editing_input_clears_focused_suggestion() {
    let mut state = TagFieldState::new()
        .with_suggestion("rust")
        .with_suggestion("ruby");
    TagField.reduce(&mut state, TagFieldAction::NavigateNext);
    TagField.reduce(&mut state, TagFieldAction::NavigateNext);
    assert_eq!(state.focused_suggestion, Some(0));
    type_text(&mut state, "ru");
    assert_eq!(state.focused_suggestion, None);
    assert_eq!(state.matches(), [0, 1]);
}

#[test]
fn enter_selects_focused_suggestion() {
    let mut state = TagFieldState::new().with_suggestion("rust");
    TagField.reduce(&mut state, TagFieldAction::NavigateNext);
    TagField.reduce(&mut state, TagFieldAction::NavigateNext);
    TagField.reduce(&mut state, TagFieldAction::Key(Key::Enter));
    assert_eq!(labels(&state), ["rust"]);
    assert!(!state.open);
}
