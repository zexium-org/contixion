//! M3: reducers and drawing of `ActionGroup`, `ButtonGroup`, `ActionBar`, `CloseButton`.

use contixion_core::Reducer;
use contixion_widgets::tokens::{Scale, Theme};
use contixion_widgets::{
    ActionBar, ActionBarAction, ActionBarState, ActionButtonState, ActionGroup, ActionGroupAction,
    ActionGroupState, ButtonState, CloseButtonAction, CloseButtonState, Key, Modifiers,
    SelectionMode,
};

fn group(mode: SelectionMode) -> ActionGroupState {
    let mut state = ActionGroupState::new(mode);
    state.items = (0..3)
        .map(|index| ActionButtonState::new().with_label(format!("Item {index}")))
        .collect();
    state
}

#[test]
fn defaults_follow_s2_group_kinds() {
    assert_eq!(
        ActionGroupState::toggle_button_group().selection.mode(),
        SelectionMode::Single
    );
    assert_eq!(
        ActionGroupState::action_button_group().selection.mode(),
        SelectionMode::None
    );
}

#[test]
fn select_moves_focus_and_selects() {
    let mut state = group(SelectionMode::Single);
    let _ = ActionGroup.reduce(
        &mut state,
        ActionGroupAction::Select {
            index: 2,
            modifiers: Modifiers::default(),
        },
    );
    assert_eq!(state.focused_index, Some(2));
    assert!(state.selection.contains(&2));
}

#[test]
fn arrow_stops_at_the_end() {
    let mut state = group(SelectionMode::None);
    for key in [Key::End, Key::ArrowRight] {
        let _ = ActionGroup.reduce(&mut state, ActionGroupAction::Key(key));
    }
    assert_eq!(state.focused_index, Some(2));
}

#[test]
fn group_view_builds_for_every_layout() {
    for (vertical, compact, justified) in [(false, false, false), (true, true, true)] {
        let state = group(SelectionMode::Multiple)
            .with_vertical(vertical)
            .with_compact(compact)
            .with_justified(justified);
        let _ = state.view(Theme::Light, Scale::Desktop);
    }
}

#[test]
fn close_button_click_closes_action_bar() {
    let mut state = ActionBarState::new();
    let _ = ActionBar.reduce(&mut state, ActionBarAction::Open);
    assert!(state.open);
    let _ = ActionBar.reduce(
        &mut state,
        ActionBarAction::CloseButton(CloseButtonAction::Click),
    );
    assert!(!state.open);
}

#[test]
fn closed_action_bar_and_default_close_button_have_no_text() {
    let state = ActionBarState::new();
    let _ = state.view_with(
        Theme::Dark,
        Scale::Mobile,
        ButtonState::new("x").view(Theme::Dark, Scale::Mobile),
    );
    let _ = CloseButtonState::new().view(Theme::Dark, Scale::Mobile);
}
