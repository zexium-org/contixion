use super::*;

pub(super) fn sample_context_menu() -> ContextMenuState {
    ContextMenuState {
        menu: sample_menu_items(),
        ..ContextMenuState::new()
    }
}

pub(super) fn sample_action_menu() -> ActionMenuState {
    ActionMenuState {
        menu: sample_menu_items(),
        ..ActionMenuState::new()
    }
}

pub(super) fn sample_menu_bar() -> MenuBarState {
    MenuBarState::new()
        .with_menu("File", sample_menu_items())
        .with_menu("Edit", sample_menu_items())
}

pub(super) fn sample_big_cells() -> Vec<Vec<String>> {
    (0..TABLE_ROWS)
        .map(|row| vec![format!("Item {row}"), (row * 7 % 1000).to_string()])
        .collect()
}

pub(super) fn sample_menu_items() -> MenuState {
    let mut menu = MenuState::new();
    menu.items = vec![
        MenuItemData::new("Cut")
            .with_icon(IconName::Cut)
            .with_shortcut("Ctrl+X"),
        MenuItemData::new("Copy")
            .with_icon(IconName::Copy)
            .with_shortcut("Ctrl+C"),
        MenuItemData::new("Paste")
            .with_icon(IconName::Paste)
            .with_shortcut("Ctrl+V"),
        MenuItemData::divider(),
        MenuItemData::new("Wrap").with_checked(true),
        MenuItemData::new("Disabled").with_disabled(true),
        MenuItemData::submenu(
            "More",
            vec![
                MenuItemData::new("Alpha"),
                MenuItemData::submenu("Beta", vec![MenuItemData::new("Deep")]),
            ],
        ),
    ];
    menu
}

pub(super) const COMBOBOX_OPTIONS: [&str; 3] = ["Spectrum", "Adobe", "Contixion"];

pub(super) fn option_menu(options: &[&str]) -> MenuState {
    let mut menu = MenuState::new();
    menu.items = options
        .iter()
        .map(|label| MenuItemData::new(*label))
        .collect();
    menu
}

/// 操作回数のカウンタ群。
#[derive(Default)]
pub(super) struct Clicks {
    pub(super) button: u32,
    pub(super) link: u32,
    pub(super) close: u32,
}
