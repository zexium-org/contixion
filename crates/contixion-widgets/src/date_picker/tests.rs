use super::*;

type Ymd = (i32, u8, u8);

fn date((year, month, day): Ymd) -> Option<CalendarDate> {
    CalendarDate::new(year, month, day)
}

/// 実在しない日付なら状態を変えない (後段の検査が失敗する)。
fn on(state: &DatePickerState, ymd: Ymd) -> DatePickerState {
    date(ymd).map_or_else(|| state.clone(), |date| state.clone().with_date(date))
}

fn ranged(state: DatePickerState, start: Ymd, end: Ymd) -> DatePickerState {
    match (date(start), date(end)) {
        (Some(start), Some(end)) => state.with_range(start, end),
        _ => state,
    }
}

#[test]
fn open_and_close() {
    let mut state = DatePickerState::new();
    DatePicker.reduce(&mut state, DatePickerAction::SetOpen(true));
    assert!(state.is_open());
    assert!(
        state
            .popover(Theme::Light, Scale::Desktop, View::empty())
            .is_some()
    );
    DatePicker.reduce(&mut state, DatePickerAction::SetOpen(false));
    assert!(
        state
            .popover(Theme::Light, Scale::Desktop, View::empty())
            .is_none()
    );
}

#[test]
fn aria_wiring_reaches_view_and_accesskit_node() {
    let mut state = DatePickerState::new();
    assert_eq!(state.aria_haspopup(), "dialog");
    assert!(!state.aria_expanded());
    let node = state.accesskit_node(None);
    assert_eq!(node.role(), Role::Button);
    assert_eq!(node.is_expanded(), Some(false));
    assert_eq!(node.has_popup(), Some(HasPopup::Dialog));
    assert!(node.controls().is_empty());

    DatePicker.reduce(&mut state, DatePickerAction::SetOpen(true));
    assert!(state.aria_expanded());
    let popup = AccessNodeId(5);
    let node = state.accesskit_node(Some(popup));
    assert_eq!(node.is_expanded(), Some(true));
    assert_eq!(node.controls(), [popup]);
    let popover = state
        .popover(Theme::Light, Scale::Desktop, View::empty())
        .expect("open popover");
    assert_eq!(popover.aria.map(|a| a.role), Some(Role::Dialog));
}

#[test]
fn read_only_blocks_edit_and_open_but_not_focus() {
    let mut state = DatePickerState::new();
    DatePicker.reduce(&mut state, DatePickerAction::SetReadOnly(true));
    DatePicker.reduce(&mut state, DatePickerAction::SetOpen(true));
    DatePicker.reduce(&mut state, DatePickerAction::SetStart(date((2026, 11, 25))));
    assert!(!state.is_open());
    assert_eq!(state.selection(), None);
    DatePicker.reduce(&mut state, DatePickerAction::SetFocused(true));
    assert!(state.focused());
}

#[test]
fn disabled_closes_and_blurs() {
    let mut state = DatePickerState::new();
    DatePicker.reduce(&mut state, DatePickerAction::SetFocused(true));
    DatePicker.reduce(&mut state, DatePickerAction::SetOpen(true));
    DatePicker.reduce(&mut state, DatePickerAction::SetDisabled(true));
    assert!(!state.is_open() && !state.focused());
}

#[test]
fn single_selection_uses_start_only() {
    let state = on(&DatePickerState::new(), (2026, 11, 25));
    let expected = date((2026, 11, 25)).map(|day| (day, day));
    assert_eq!(state.selection(), expected);
}

#[test]
fn range_needs_both_ends() {
    let state = DatePickerState::new().with_selection_mode(DatePickerSelectionMode::Range);
    assert_eq!(on(&state, (2026, 11, 25)).selection(), None);
}

#[test]
fn range_rejects_reversed_ends() {
    let state = DatePickerState::new().with_selection_mode(DatePickerSelectionMode::Range);
    assert!(ranged(state.clone(), (2026, 11, 25), (2026, 11, 20)).is_out_of_range());
    let ordered = ranged(state, (2026, 11, 20), (2026, 11, 25));
    assert!(!ordered.is_out_of_range());
    assert!(ordered.selection().is_some());
}

#[test]
fn toggle_and_dismiss_follow_is_open() {
    let mut state = DatePickerState::new();
    assert!(!state.is_open());
    DatePicker.reduce(&mut state, DatePickerAction::ToggleOpen);
    assert!(state.is_open() && state.options.is_open);
    DatePicker.reduce(&mut state, DatePickerAction::ToggleOpen);
    assert!(!state.is_open());
    DatePicker.reduce(&mut state, DatePickerAction::SetOpen(true));
    DatePicker.reduce(&mut state, DatePickerAction::Dismiss);
    assert!(!state.is_open());
    // 閉じているときの Dismiss は何もしない。
    DatePicker.reduce(&mut state, DatePickerAction::Dismiss);
    assert!(!state.is_open());
    assert!(DatePickerState::new().with_open(true).is_open());
}

#[test]
fn read_only_and_disabled_block_toggle() {
    let mut state = DatePickerState::new();
    DatePicker.reduce(&mut state, DatePickerAction::SetReadOnly(true));
    DatePicker.reduce(&mut state, DatePickerAction::ToggleOpen);
    assert!(!state.is_open());
    DatePicker.reduce(&mut state, DatePickerAction::SetReadOnly(false));
    DatePicker.reduce(&mut state, DatePickerAction::ToggleOpen);
    assert!(state.is_open());
    // 読み取り専用にすると閉じ、Dismiss は読み取り専用でも通る。
    DatePicker.reduce(&mut state, DatePickerAction::SetReadOnly(true));
    assert!(!state.is_open());
    let mut state = DatePickerState::new().with_open(true);
    DatePicker.reduce(&mut state, DatePickerAction::SetDisabled(true));
    assert!(!state.is_open());
    DatePicker.reduce(&mut state, DatePickerAction::ToggleOpen);
    assert!(!state.is_open());
}
