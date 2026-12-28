use super::*;
use crate::tokens::{Scale, Theme};
use crate::view::{self, View};
use contixion_core::Reducer;
use contixion_design_data::components::ComboBoxMenuTrigger;
use contixion_icons::IconName;
use contixion_input::TextInputAction;

fn fixture() -> ComboboxState {
    ComboboxState::new().with_items(["Apple", "Apricot", "Banana"])
}

fn act(state: &mut ComboboxState, action: ComboboxAction) {
    Combobox.reduce(state, action);
}

fn texts(view: &View, out: &mut Vec<(String, [f32; 4])>) {
    if let Some(text) = &view.text {
        out.push((text.text.clone(), text.color));
    }
    for child in &view.children {
        texts(child, out);
    }
}

#[test]
fn populated_syncs_with_input_emptiness() {
    let mut state = fixture();
    assert!(!state.is_populated() && !state.options.is_populated);
    assert!(ComboboxState::with_value("Apple").is_populated());
    assert!(!ComboboxState::with_value("").is_populated());
    act(&mut state, ComboboxAction::SetValue("Apple".to_owned()));
    assert!(state.is_populated());
    act(&mut state, ComboboxAction::SetValue(String::new()));
    assert!(!state.is_populated());
    act(
        &mut state,
        ComboboxAction::Input(TextInputAction::Insert("A".to_owned())),
    );
    assert!(state.is_populated());
    act(
        &mut state,
        ComboboxAction::Input(TextInputAction::DeleteBackward),
    );
    assert!(!state.is_populated());
}

#[test]
fn placeholder_drawn_only_when_unpopulated() {
    let mut state = ComboboxState::new().with_placeholder("Choose");
    let mut drawn = Vec::new();
    texts(&state.view(Theme::Light, Scale::Desktop), &mut drawn);
    let placeholder = drawn.iter().find(|(text, _)| text == "Choose");
    assert!(placeholder.is_some());
    // placeholder は値より薄い色。
    let subdued = view::subdued_color(Theme::Light, Scale::Desktop);
    assert_eq!(placeholder.map(|(_, color)| *color), Some(subdued));
    act(&mut state, ComboboxAction::SetValue("Apple".to_owned()));
    let mut drawn = Vec::new();
    texts(&state.view(Theme::Light, Scale::Desktop), &mut drawn);
    assert!(drawn.iter().all(|(text, _)| text != "Choose"));
    assert!(drawn.iter().any(|(text, _)| text == "Apple"));
}

#[test]
fn input_opens_unless_manual() {
    let mut state = fixture();
    act(
        &mut state,
        ComboboxAction::Input(TextInputAction::Insert("Ap".to_owned())),
    );
    assert!(state.open);
    assert_eq!(state.matches(), vec![0, 1]);

    let mut manual = fixture().with_menu_trigger(ComboBoxMenuTrigger::Manual);
    act(
        &mut manual,
        ComboboxAction::Input(TextInputAction::Insert("Ap".to_owned())),
    );
    assert!(!manual.open);
    // カーソル移動だけでは開かない。
    let mut moved = fixture();
    act(
        &mut moved,
        ComboboxAction::Input(TextInputAction::MoveHome { extend: false }),
    );
    assert!(!moved.open);
}

#[test]
fn focus_opens_only_with_focus_trigger() {
    let mut state = fixture().with_menu_trigger(ComboBoxMenuTrigger::Focus);
    act(&mut state, ComboboxAction::SetFocused(true));
    assert!(state.open);
    let mut input_trigger = fixture();
    act(&mut input_trigger, ComboboxAction::SetFocused(true));
    assert!(!input_trigger.open);
}

#[test]
fn navigate_opens_moves_and_clamps() {
    let mut state = fixture();
    act(&mut state, ComboboxAction::NavigateNext);
    assert!(state.open);
    assert_eq!(state.highlighted, Some(0));
    act(&mut state, ComboboxAction::NavigateNext);
    act(&mut state, ComboboxAction::NavigateNext);
    assert_eq!(state.highlighted, Some(2));
    // 端では折り返さない。
    act(&mut state, ComboboxAction::NavigateNext);
    assert_eq!(state.highlighted, Some(2));
    act(&mut state, ComboboxAction::NavigatePrevious);
    assert_eq!(state.highlighted, Some(1));

    let mut from_end = fixture();
    act(&mut from_end, ComboboxAction::NavigatePrevious);
    assert!(from_end.open);
    assert_eq!(from_end.highlighted, Some(2));
}

#[test]
fn navigate_skips_non_matches() {
    let mut state = ComboboxState::with_value("ap").with_items(["Apple", "Banana", "Grape"]);
    act(&mut state, ComboboxAction::NavigateNext);
    assert_eq!(state.highlighted, Some(0));
    act(&mut state, ComboboxAction::NavigateNext);
    assert_eq!(state.highlighted, Some(2));
}

#[test]
fn activate_and_select_close_with_value() {
    let mut state = fixture();
    act(&mut state, ComboboxAction::NavigateNext);
    act(&mut state, ComboboxAction::NavigateNext);
    act(&mut state, ComboboxAction::Activate);
    assert!(!state.open);
    assert_eq!(state.value(), "Apricot");
    assert!(state.is_populated());

    let mut direct = fixture();
    act(&mut direct, ComboboxAction::ToggleOpen);
    act(&mut direct, ComboboxAction::Select(2));
    assert!(!direct.open);
    assert_eq!(direct.value(), "Banana");
    // 範囲外は無視する。
    act(&mut direct, ComboboxAction::Select(9));
    assert_eq!(direct.value(), "Banana");
}

#[test]
fn dismiss_closes_without_changing_value() {
    let mut state = ComboboxState::with_value("Apple").with_items(["Apple", "Banana"]);
    act(&mut state, ComboboxAction::ToggleOpen);
    assert!(state.open);
    assert_eq!(state.highlighted, Some(0));
    act(&mut state, ComboboxAction::Dismiss);
    assert!(!state.open);
    assert_eq!(state.highlighted, None);
    assert_eq!(state.value(), "Apple");
}

#[test]
fn disabled_ignores_and_closes() {
    let mut state = fixture();
    act(&mut state, ComboboxAction::ToggleOpen);
    act(&mut state, ComboboxAction::SetDisabled(true));
    assert!(!state.open);
    act(&mut state, ComboboxAction::NavigateNext);
    act(
        &mut state,
        ComboboxAction::Input(TextInputAction::Insert("A".to_owned())),
    );
    assert!(!state.open && state.value().is_empty());
}

fn rich_fixture() -> ComboboxState {
    ComboboxState::new()
        .with_item(
            ComboboxItem::new("Apple")
                .with_icon(IconName::Checkmark)
                .with_description("A fruit"),
        )
        .with_item(ComboboxItem::new("Apricot").with_disabled(true))
        .with_item(ComboboxItem::new("Banana"))
}

#[test]
fn disabled_item_is_listed_but_not_navigable_or_selectable() {
    let mut state = rich_fixture();
    assert_eq!(state.matches(), vec![0, 1, 2]);
    assert_eq!(state.navigable(), vec![0, 2]);
    act(&mut state, ComboboxAction::NavigateNext);
    act(&mut state, ComboboxAction::NavigateNext);
    assert_eq!(state.highlighted, Some(2));
    act(&mut state, ComboboxAction::Select(1));
    assert!(state.open && state.value().is_empty());
    // 値が無効な候補と一致しても強調しない。
    act(&mut state, ComboboxAction::SetValue("Apricot".to_owned()));
    assert_eq!(state.highlighted, None);
}

#[test]
fn menu_and_view_carry_icon_description_and_disabled() {
    let mut state = rich_fixture();
    act(&mut state, ComboboxAction::NavigateNext);
    let menu = state.menu();
    assert_eq!(menu.items.len(), 3);
    assert_eq!(menu.items[0].icon, Some(IconName::Checkmark));
    assert!(menu.items[1].disabled);
    assert_eq!(menu.focused, Some(0));
    let mut drawn = Vec::new();
    texts(&state.view(Theme::Light, Scale::Desktop), &mut drawn);
    assert!(drawn.iter().any(|(text, _)| text == "A fruit"));
    assert!(drawn.iter().any(|(text, _)| text == "Apricot"));
}

#[test]
fn read_only_blocks_edit_open_and_select_but_not_focus() {
    let mut state = rich_fixture().with_read_only(true);
    assert!(state.is_read_only());
    act(
        &mut state,
        ComboboxAction::Input(TextInputAction::Insert("A".to_owned())),
    );
    act(&mut state, ComboboxAction::ToggleOpen);
    act(&mut state, ComboboxAction::NavigateNext);
    act(&mut state, ComboboxAction::Select(0));
    assert!(!state.open && state.value().is_empty());
    act(&mut state, ComboboxAction::SetFocused(true));
    act(&mut state, ComboboxAction::SetHovered(true));
    assert!(state.focused && state.hovered && !state.open);
    // `SetValue` はプログラム側の設定として通す。
    act(&mut state, ComboboxAction::SetValue("Apple".to_owned()));
    assert_eq!(state.value(), "Apple");
    act(&mut state, ComboboxAction::SetReadOnly(false));
    act(&mut state, ComboboxAction::ToggleOpen);
    assert!(state.open);
    // 開いた状態で読み取り専用にすると閉じる。
    act(&mut state, ComboboxAction::SetReadOnly(true));
    assert!(!state.open);
}

#[test]
fn blur_closes() {
    let mut state = fixture().with_menu_trigger(ComboBoxMenuTrigger::Focus);
    act(&mut state, ComboboxAction::SetFocused(true));
    assert!(state.open);
    act(&mut state, ComboboxAction::NavigateNext);
    act(&mut state, ComboboxAction::SetFocused(false));
    assert!(!state.focused && !state.open);
    assert_eq!(state.highlighted, None);
}
