use super::*;
use crate::action_button::ActionButtonState;
use crate::selection::SelectionMode;
use crate::tokens::{Scale, Theme};
use crate::view::View;
use contixion_core::Reducer;
use contixion_design_data::components::ActionGroupOverflowMode;
use contixion_input::{Key, Modifiers};

fn fixture() -> ActionGroupState {
    let mut group = ActionGroupState::new(SelectionMode::Single)
        .with_overflow_mode(ActionGroupOverflowMode::Collapse);
    for label in ["One", "Two"] {
        group = group.with_item(ActionButtonState::new().with_label(label));
    }
    group
}

fn act(state: &mut ActionGroupState, action: ActionGroupAction) {
    let _ = ActionGroup.reduce(state, action);
}

#[test]
fn overflow_toggle_and_dismiss() {
    let mut state = fixture();
    assert_eq!(state.aria_haspopup(), "menu");
    act(&mut state, ActionGroupAction::ToggleOverflowMenu);
    assert!(state.is_menu_open && state.aria_expanded());
    act(&mut state, ActionGroupAction::DismissOverflowMenu);
    assert!(!state.is_menu_open);
    act(&mut state, ActionGroupAction::ToggleOverflowMenu);
    act(&mut state, ActionGroupAction::Key(Key::Escape));
    assert!(!state.is_menu_open);
}

#[test]
fn wrap_mode_ignores_overflow_actions() {
    let mut state = fixture().with_overflow_mode(ActionGroupOverflowMode::Wrap);
    act(&mut state, ActionGroupAction::ToggleOverflowMenu);
    assert!(!state.is_menu_open);
}

#[test]
fn disabled_group_rejects_toggle_but_accepts_dismiss() {
    let mut state = fixture();
    act(&mut state, ActionGroupAction::ToggleOverflowMenu);
    state.options.is_disabled = true;
    act(&mut state, ActionGroupAction::DismissOverflowMenu);
    assert!(!state.is_menu_open);
    act(&mut state, ActionGroupAction::ToggleOverflowMenu);
    assert!(!state.is_menu_open);
}

#[test]
fn overflow_menu_mirrors_items_and_selection() {
    let mut state = fixture();
    act(
        &mut state,
        ActionGroupAction::Select {
            index: 1,
            modifiers: Modifiers::default(),
        },
    );
    let menu = state.overflow_menu();
    assert_eq!(menu.items.len(), 2);
    assert_eq!(menu.items[1].label, "Two");
    assert!(menu.items[1].selected);
    assert_eq!(menu.selected_index, Some(1));
}

#[test]
fn focus_stops_at_both_ends() {
    let mut state = fixture();
    act(&mut state, ActionGroupAction::Key(Key::End));
    act(&mut state, ActionGroupAction::Key(Key::ArrowRight));
    assert_eq!(state.focused_index, Some(1));
    act(&mut state, ActionGroupAction::Key(Key::Home));
    act(&mut state, ActionGroupAction::Key(Key::ArrowLeft));
    assert_eq!(state.focused_index, Some(0));
}

fn measure(run: &crate::view::TextRun) -> [f32; 2] {
    [
        crate::num::usize_f32(run.text.chars().count()) * run.size * 0.5,
        run.size,
    ]
}

fn texts(view: &View, out: &mut Vec<String>) {
    if let Some(text) = &view.text {
        out.push(text.text.clone());
    }
    for child in &view.children {
        texts(child, out);
    }
}

fn three() -> ActionGroupState {
    let mut group = ActionGroupState::new(SelectionMode::Single)
        .with_overflow_mode(ActionGroupOverflowMode::Collapse);
    for label in ["One", "Two", "Three"] {
        group = group.with_item(ActionButtonState::new().with_label(label));
    }
    group
}

#[test]
fn fit_all_shown_hides_button_and_blocks_toggle() {
    let mut state = three();
    state.fit(Scale::Desktop, &measure, 10_000.0);
    assert_eq!(state.visible_count, Some(3));
    assert!(state.overflow_menu().items.is_empty());
    act(&mut state, ActionGroupAction::ToggleOverflowMenu);
    assert!(!state.is_menu_open);
    let mut drawn = Vec::new();
    texts(&state.view(Theme::Light, Scale::Desktop), &mut drawn);
    assert_eq!(drawn, ["One", "Two", "Three"]);
}

#[test]
fn fit_narrow_collapses_suffix_into_menu() {
    let mut state = three();
    state.fit(Scale::Desktop, &measure, 90.0);
    let shown = state.visible_count.expect("fitted");
    assert!((1..3).contains(&shown), "shown={shown}");
    let menu = state.overflow_menu();
    assert_eq!(menu.items.len(), 3 - shown);
    assert_eq!(menu.items[0].label, ["One", "Two", "Three"][shown]);
    let mut drawn = Vec::new();
    texts(&state.view(Theme::Light, Scale::Desktop), &mut drawn);
    assert_eq!(drawn.len(), shown);
    // 開くとメニューの項目も描かれる。
    act(&mut state, ActionGroupAction::ToggleOverflowMenu);
    assert!(state.is_menu_open);
    let mut drawn = Vec::new();
    texts(&state.view(Theme::Light, Scale::Desktop), &mut drawn);
    assert_eq!(drawn.len(), 3);
}

#[test]
fn fit_tiny_shows_only_button_and_wrap_clears() {
    let mut state = three();
    state.fit(Scale::Desktop, &measure, 1.0);
    assert_eq!(state.visible_count, Some(0));
    assert_eq!(state.overflow_menu().items.len(), 3);
    let mut wrap = three().with_overflow_mode(ActionGroupOverflowMode::Wrap);
    wrap.fit(Scale::Desktop, &measure, 1.0);
    assert_eq!(wrap.visible_count, None);
}

#[test]
fn view_with_fits_without_mutating() {
    let state = three();
    let mut drawn = Vec::new();
    texts(
        &state.view_with(Theme::Light, Scale::Desktop, &measure, 90.0),
        &mut drawn,
    );
    assert!(drawn.len() < 3);
    assert_eq!(state.visible_count, None);
}
