use super::*;

/// `platform.tokens.json` の `legacyKey` が `menu-minimum-width` の項目の `value` (px)。
fn platform_px(legacy_key: &str) -> Option<f32> {
    let text = include_str!("../../../../platform/extensions/tokens/platform.tokens.json");
    let needle = format!("\"legacyKey\": \"{legacy_key}\"");
    let (_, rest) = text.split_once(&needle)?;
    let (_, after_val) = rest.split_once("\"value\": \"")?;
    let (val_str, _) = after_val.split_once('"')?;
    val_str.strip_suffix("px")?.parse().ok()
}

fn fixture(mode: SelectionMode) -> MenuState {
    let mut state = MenuState::new().with_selection_mode(mode);
    state.items = vec![
        MenuItemData::new("Cut"),
        MenuItemData::new("Copy"),
        MenuItemData::new("Paste").with_disabled(true),
    ];
    state
}

fn key(state: &mut MenuState, key: Key) {
    let _ = Menu.reduce(state, MenuAction::Key(key));
}

#[test]
fn traversal_stops_at_both_ends() {
    let mut state = fixture(SelectionMode::None);
    key(&mut state, Key::End);
    assert_eq!(state.focused, Some(1));
    key(&mut state, Key::ArrowDown);
    assert_eq!(state.focused, Some(1));
    key(&mut state, Key::Home);
    key(&mut state, Key::ArrowUp);
    assert_eq!(state.focused, Some(0));
}

#[test]
fn single_choose_replaces_and_never_empties() {
    let mut state = fixture(SelectionMode::Single);
    let _ = Menu.reduce(&mut state, MenuAction::Activate { level: 0, index: 0 });
    assert_eq!(state.selected_index, Some(0));
    let _ = Menu.reduce(&mut state, MenuAction::Activate { level: 0, index: 1 });
    assert_eq!(
        (
            state.selected_index,
            state.items[0].selected,
            state.items[1].selected
        ),
        (Some(1), false, true)
    );
    let _ = Menu.reduce(&mut state, MenuAction::Activate { level: 0, index: 1 });
    assert_eq!(state.selected_index, Some(1));
    assert!(!state.allows_empty_selection());
}

#[test]
fn multiple_choose_toggles_and_allows_empty() {
    let mut state = fixture(SelectionMode::Multiple);
    for index in [0, 1, 0] {
        let _ = Menu.reduce(&mut state, MenuAction::Activate { level: 0, index });
    }
    assert_eq!(
        (state.items[0].selected, state.items[1].selected),
        (false, true)
    );
    let _ = Menu.reduce(&mut state, MenuAction::Activate { level: 0, index: 1 });
    assert_eq!(state.selected_index, None);
    assert!(state.allows_empty_selection());
}

#[test]
fn no_selection_activate_only_records() {
    let mut state = MenuState::new();
    state.items = vec![MenuItemData::new("Cut")];
    assert_eq!(state.choose_mode(), SelectionMode::None);
    let _ = Menu.reduce(&mut state, MenuAction::Activate { level: 0, index: 0 });
    assert_eq!(state.activated(), Some([0].as_slice()));
    assert!(!state.items[0].selected);
    assert_eq!(state.selected_index, None);
}

#[test]
fn dismiss_at_root_sets_flag_and_escape_closes_submenu_first() {
    let mut state = MenuState::new();
    state.items = vec![MenuItemData::submenu(
        "More",
        vec![MenuItemData::new("Alpha")],
    )];
    key(&mut state, Key::ArrowDown);
    key(&mut state, Key::ArrowRight);
    key(&mut state, Key::Escape);
    assert!(!state.is_dismissed());
    assert!(state.at_root());
    key(&mut state, Key::Escape);
    assert!(state.take_dismissed());
    assert!(!state.is_dismissed());
    let _ = Menu.reduce(&mut state, MenuAction::Dismiss);
    assert!(state.is_dismissed());
}

#[test]
fn submenu_aria_wiring_reaches_view_and_accesskit_node() {
    let mut state = MenuState::new();
    state.items = vec![
        MenuItemData::new("Cut"),
        MenuItemData::submenu("More", vec![MenuItemData::new("Alpha")]),
    ];
    assert_eq!(state.accesskit_node().role(), Role::Menu);
    let closed = state.item_node(0, 1, None).expect("submenu item");
    assert_eq!(closed.role(), Role::MenuItem);
    assert_eq!(closed.is_expanded(), Some(false));
    assert_eq!(closed.has_popup(), Some(HasPopup::Menu));
    assert!(closed.controls().is_empty());
    // 通常項目は expanded / haspopup を持たない。
    let plain = state.item_node(0, 0, None).expect("plain item");
    assert_eq!(plain.is_expanded(), None);
    assert_eq!(plain.has_popup(), None);
    assert!(state.item_node(0, 2, None).is_none());

    let view = state.view(Theme::Light, Scale::Desktop);
    assert_eq!(view.aria.map(|a| a.role), Some(Role::Menu));
    assert_eq!(view.children[1].aria.and_then(|a| a.expanded), Some(false));

    key(&mut state, Key::ArrowDown);
    key(&mut state, Key::ArrowDown);
    key(&mut state, Key::ArrowRight);
    let popup = AccessNodeId(9);
    let open = state.item_node(0, 1, Some(popup)).expect("submenu item");
    assert_eq!(open.is_expanded(), Some(true));
    assert_eq!(open.controls(), [popup]);
    let view = state.view(Theme::Light, Scale::Desktop);
    assert_eq!(view.children[1].aria.and_then(|a| a.expanded), Some(true));
}

#[test]
fn min_width_equals_the_platform_token() {
    assert_eq!(platform_px("menu-minimum-width"), Some(MIN_WIDTH));
}

#[test]
fn presence_enters_and_exits() {
    let mut state = fixture(SelectionMode::None);
    // 既定は開いた状態で静止 (単独描画は従来どおり)。
    assert!(state.is_open() && state.is_present() && !state.animating());
    let _ = Menu.reduce(&mut state, MenuAction::Close);
    assert!(!state.is_open() && state.is_present() && state.is_exiting());
    let _ = Menu.reduce(&mut state, MenuAction::Tick(Duration::from_millis(75)));
    let mid = state.view(Theme::Light, Scale::Desktop);
    assert!(mid.node_count() > 1 && mid.paint.fill[3] < 1.0);
    let _ = Menu.reduce(&mut state, MenuAction::Tick(Duration::from_millis(500)));
    assert!(!state.is_present());
    assert_eq!(state.view(Theme::Light, Scale::Desktop).node_count(), 1);
    let _ = Menu.reduce(&mut state, MenuAction::Open);
    assert!(state.is_open() && state.is_present() && state.animating());
    let _ = Menu.reduce(&mut state, MenuAction::Tick(Duration::from_millis(500)));
    assert_eq!(state.presence_value(), 1.0);
}
