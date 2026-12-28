//! メニュー・選択系部品の挙動テスト。

use super::helpers::*;
use crate::schema::{BehaviorFailure, BehaviorTest};
use contixion_core::Reducer;
use contixion_widgets::{
    ActionButtonAction, Combobox, ComboboxAction, ComboboxState, Menu, MenuAction, MenuItemData,
    MenuState, Picker, PickerAction, PickerState,
};
use contixion_widgets::{TagField, TagFieldAction, TagFieldState, TextInputAction};
use contixion_widgets_extras::{
    ActionMenu, ActionMenuAction, ActionMenuState, ContextMenu, ContextMenuAction,
    ContextMenuState, MenuBar, MenuBarAction, MenuBarState,
};

/// メニューの標準内容: 0 Cut, 1 Copy, 2 区切り, 3 Paste (無効), 4 More (Alpha, Beta), 5 Wrap (checked=false)。
fn menu_fixture() -> MenuState {
    let mut state = MenuState::new();
    state.items = vec![
        MenuItemData::new("Cut"),
        MenuItemData::new("Copy"),
        MenuItemData::divider(),
        MenuItemData::new("Paste").with_disabled(true),
        MenuItemData::submenu(
            "More",
            vec![MenuItemData::new("Alpha"), MenuItemData::new("Beta")],
        ),
        MenuItemData::new("Wrap").with_checked(false),
    ];
    state
}

/// `Name(a,b)` の 2 引数を添字の組にする。
fn level_index(args: &str) -> Option<(usize, usize)> {
    let (level, index) = args.split_once(',')?;
    Some((level.trim().parse().ok()?, index.trim().parse().ok()?))
}

/// 操作: `Select(i)`, `Key(名前)`, `Hover(階層,i)`, `Activate(階層,i)`。
fn menu_action(text: &str) -> Option<MenuAction> {
    let (name, args) = call(text)?;
    match name {
        "Select" => Some(MenuAction::Select(args.trim().parse().ok()?)),
        "Key" => Some(MenuAction::Key(key_named(args)?)),
        "Hover" => level_index(args).map(|(level, index)| MenuAction::Hover { level, index }),
        "Activate" => level_index(args).map(|(level, index)| MenuAction::Activate { level, index }),
        _ => None,
    }
}

fn path_text(path: &[usize]) -> String {
    path.iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(".")
}

/// `menu` の状態の期待値: `selected_index`, `focused`, `open_submenu` (`4`, `4.1`), `activated`, `checked` (項目 5)。
fn menu_expectation(menu: &MenuState, exp: &str) -> Option<bool> {
    let (key, value) = exp.split_once('=')?;
    Some(match key {
        "selected_index" => value == index_text(menu.selected_index),
        "focused" => value == index_text(menu.focused),
        "open_submenu" => value == path_text(&menu.open_submenu),
        "activated" => value == menu.activated().map_or_else(String::new, path_text),
        "checked" => flag_arg(value) == menu.items.get(5).and_then(|item| item.checked),
        _ => return None,
    })
}

pub(super) fn behavior_menu(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut state = menu_fixture();
    for text in &b.sequence {
        match menu_action(text) {
            Some(action) => {
                let _ = Menu.reduce(&mut state, action);
            }
            None => failures.push(BehaviorFailure {
                name: b.name.clone(),
                message: format!("解釈できない操作: {text}"),
            }),
        }
    }
    for exp in &b.expected {
        if menu_expectation(&state, exp) != Some(true) {
            failures.push(BehaviorFailure {
                name: b.name.clone(),
                message: format!("期待値: {exp}, 実際: {state:?}"),
            });
        }
    }
}

/// 操作: `Open(x,y)`, `Close`, 他は `menu_action`。期待値: `open`, `at=x,y`, `menu_action` の期待値。
pub(super) fn behavior_context_menu(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut state = ContextMenuState::new();
    state.menu = menu_fixture();
    for text in &b.sequence {
        let action = match call(text) {
            Some(("Open", args)) => args
                .split_once(',')
                .and_then(|(x, y)| Some([x.trim().parse().ok()?, y.trim().parse().ok()?]))
                .map(|at| ContextMenuAction::Open { at }),
            Some(("Close", _)) => Some(ContextMenuAction::Close),
            _ => menu_action(text).map(ContextMenuAction::Menu),
        };
        match action {
            Some(action) => {
                let _ = ContextMenu.reduce(&mut state, action);
            }
            None => failures.push(BehaviorFailure {
                name: b.name.clone(),
                message: format!("解釈できない操作: {text}"),
            }),
        }
    }
    for exp in &b.expected {
        let ok = match exp.split_once('=') {
            Some(("open", value)) => Some(flag_arg(value) == Some(state.open)),
            Some(("at", value)) => Some(value == format!("{},{}", state.at[0], state.at[1])),
            _ => menu_expectation(&state.menu, exp),
        };
        if ok != Some(true) {
            failures.push(BehaviorFailure {
                name: b.name.clone(),
                message: format!("期待値: {exp}, 実際: {state:?}"),
            });
        }
    }
}

/// 操作: `Click`, 他は `menu_action`。期待値: `open`, `menu_action` の期待値。
pub(super) fn behavior_action_menu(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut state = ActionMenuState::new();
    state.menu = menu_fixture();
    for text in &b.sequence {
        let action = if text == "Click" {
            Some(ActionMenuAction::Button(ActionButtonAction::Click))
        } else if let Some(("Key", args)) = call(text) {
            key_named(args).map(ActionMenuAction::Key)
        } else {
            menu_action(text).map(ActionMenuAction::Menu)
        };
        match action {
            Some(action) => {
                let _ = ActionMenu.reduce(&mut state, action);
            }
            None => failures.push(BehaviorFailure {
                name: b.name.clone(),
                message: format!("解釈できない操作: {text}"),
            }),
        }
    }
    for exp in &b.expected {
        let ok = match exp.split_once('=') {
            Some(("open", value)) => Some(flag_arg(value) == Some(state.popover.open)),
            _ => menu_expectation(&state.menu, exp),
        };
        if ok != Some(true) {
            failures.push(BehaviorFailure {
                name: b.name.clone(),
                message: format!("期待値: {exp}, 実際: {state:?}"),
            });
        }
    }
}

/// メニューバーの標準内容: File と Edit。どちらも `menu_fixture`。
/// 操作: `Open(i)`, `Hover(i)`, `Close`, `Key(名前)`, `Activate(階層,i)`。
/// 期待値: `open=i` (空は閉), `bar_focused=i`, 開いているメニューについて `menu_action` の期待値。
pub(super) fn behavior_menu_bar(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut state = MenuBarState::new()
        .with_menu("File", menu_fixture())
        .with_menu("Edit", menu_fixture());
    for text in &b.sequence {
        let action = match call(text) {
            Some(("Open", args)) => args.trim().parse().ok().map(MenuBarAction::Open),
            Some(("Hover", args)) => args.trim().parse().ok().map(MenuBarAction::Hover),
            Some(("Close", _)) => Some(MenuBarAction::Close),
            Some(("Key", args)) => key_named(args).map(MenuBarAction::Key),
            _ => menu_action(text).map(MenuBarAction::Menu),
        };
        match action {
            Some(action) => {
                let _ = MenuBar.reduce(&mut state, action);
            }
            None => failures.push(BehaviorFailure {
                name: b.name.clone(),
                message: format!("解釈できない操作: {text}"),
            }),
        }
    }
    let shown = state
        .open
        .or(state.focused)
        .and_then(|i| state.menus.get(i));
    for exp in &b.expected {
        let ok = match exp.split_once('=') {
            Some(("open", value)) => Some(value == index_text(state.open)),
            Some(("bar_focused", value)) => Some(value == index_text(state.focused)),
            _ => shown.and_then(|(_, menu)| menu_expectation(menu, exp)),
        };
        if ok != Some(true) {
            failures.push(BehaviorFailure {
                name: b.name.clone(),
                message: format!("期待値: {exp}, 実際: {state:?}"),
            });
        }
    }
}

pub(super) fn behavior_picker(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut picker = Picker;
    let mut state = PickerState::new();
    for action_str in &b.sequence {
        if action_str == "Select(Option1)" {
            picker.reduce(&mut state, PickerAction::Select("Option1".to_string()));
        }
    }
    for exp in &b.expected {
        if exp == "selected=Option1" && state.value.as_deref() != Some("Option1") {
            failures.push(BehaviorFailure {
                name: b.name.clone(),
                message: format!("期待値: selected=Option1, 実際: {:?}", state.value),
            });
        }
    }
}

pub(super) fn behavior_combobox(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut combobox = Combobox;
    let mut state = ComboboxState::new();
    for action_str in &b.sequence {
        if action_str == "SetValue(Apple)" {
            combobox.reduce(&mut state, ComboboxAction::SetValue("Apple".to_string()));
        }
    }
    for exp in &b.expected {
        if exp == "value=Apple" && state.value() != "Apple" {
            failures.push(BehaviorFailure {
                name: b.name.clone(),
                message: format!("期待値: value=Apple, 実際: {}", state.value()),
            });
        }
    }
}

pub(super) fn behavior_tag_field(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut tag_field = TagField;
    let mut state = TagFieldState::new();
    for action_str in &b.sequence {
        let action = match action_str.as_str() {
            "NavigateNext" => Some(TagFieldAction::NavigateNext),
            "NavigatePrevious" => Some(TagFieldAction::NavigatePrevious),
            "Dismiss" => Some(TagFieldAction::Dismiss),
            other => other
                .strip_prefix("Input(")
                .and_then(|rest| rest.strip_suffix(')'))
                .map(|text| TagFieldAction::Input(TextInputAction::Insert(text.to_owned()))),
        };
        match action {
            Some(action) => {
                tag_field.reduce(&mut state, action);
            }
            None => failures.push(BehaviorFailure {
                name: b.name.clone(),
                message: format!("未知の操作: {action_str}"),
            }),
        }
    }
    for exp in &b.expected {
        if exp != &format!("open={}", state.open) {
            failures.push(BehaviorFailure {
                name: b.name.clone(),
                message: format!("期待値: {exp}, 実際: open={}", state.open),
            });
        }
    }
}
