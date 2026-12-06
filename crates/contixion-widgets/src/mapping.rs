//! Spectrum Design Data (SDD) のアクセシビリティ・キー割り当て写像表 (§22.5)。
//!
//! 1. SDD `role` (21 語) → `accesskit::Role`
//! 2. SDD `keyboardIntents` (9 語) → `Key` 列
//! 3. SDD 状態属性 (`communicates`, `blocksInteraction`) → AccessKit ノード属性

use accesskit::Role;
use contixion_input::Key;

/// SDD 標準語彙で定義される 21 語の role。
pub const SDD_STANDARD_ROLES: [&str; 21] = [
    "button",
    "checkbox",
    "combobox",
    "dialog",
    "grid",
    "group",
    "link",
    "menu",
    "meter",
    "progressbar",
    "radio",
    "slider",
    "spinbutton",
    "switch",
    "textbox",
    "tooltip",
    "tree",
    "tab",
    "tablist",
    "status",
    "alert",
];

/// SDD 標準語彙で定義される 9 語の keyboard intent。
pub const SDD_KEYBOARD_INTENTS: [&str; 9] = [
    "activate",
    "collapse",
    "decrement",
    "dismiss",
    "expand",
    "increment",
    "navigate-items",
    "navigate-options",
    "select-all",
];

/// 写像表 1: SDD `role` → `accesskit::Role`。
///
/// SDD 標準 21 語および platform 拡張 custom role を `accesskit::Role` へ写像する。
#[must_use]
pub fn sdd_role_to_accesskit(role: &str) -> Option<Role> {
    match role {
        "button" => Some(Role::Button),
        "checkbox" => Some(Role::CheckBox),
        "combobox" => Some(Role::ComboBox),
        "dialog" => Some(Role::Dialog),
        "grid" => Some(Role::Grid),
        "group" => Some(Role::Group),
        "link" => Some(Role::Link),
        "list" => Some(Role::List),
        "listitem" => Some(Role::ListItem),
        "menu" => Some(Role::Menu),
        "meter" => Some(Role::Meter),
        "progressbar" => Some(Role::ProgressIndicator),
        "radio" => Some(Role::RadioButton),
        "slider" => Some(Role::Slider),
        "spinbutton" => Some(Role::SpinButton),
        "switch" => Some(Role::Switch),
        "textbox" => Some(Role::TextInput),
        "tooltip" => Some(Role::Tooltip),
        "tree" => Some(Role::Tree),
        "tab" => Some(Role::Tab),
        "tablist" => Some(Role::TabList),
        "status" => Some(Role::Status),
        "alert" => Some(Role::Alert),

        "radiogroup" => Some(Role::RadioGroup),
        "toolbar" => Some(Role::Toolbar),
        "scroll-view" => Some(Role::ScrollView),
        "scroll-bar" => Some(Role::ScrollBar),
        "disclosure-triangle" => Some(Role::DisclosureTriangle),
        "menu-bar" => Some(Role::MenuBar),
        "navigation" => Some(Role::Navigation),
        "splitter" => Some(Role::Splitter),
        "window" => Some(Role::Window),
        "image" => Some(Role::Image),
        "generic-container" => Some(Role::GenericContainer),
        _ => None,
    }
}

/// SDD `role` 意味語彙が AccessKit の具体的な `Role` に適合するかを判定する。
#[must_use]
pub fn sdd_role_matches_accesskit(role: &str, actual: Role) -> bool {
    match role {
        "dialog" => actual == Role::Dialog || actual == Role::AlertDialog,
        "textbox" => matches!(
            actual,
            Role::TextInput | Role::MultilineTextInput | Role::Search
        ),
        "searchbox" => actual == Role::Search,
        "toolbar" => matches!(actual, Role::Toolbar | Role::RadioGroup),
        "grid" => actual == Role::Grid || actual == Role::Table,
        "slider" => actual == Role::Slider || actual == Role::Group,
        "listitem" => actual == Role::ListItem || actual == Role::List,
        _ => sdd_role_to_accesskit(role) == Some(actual),
    }
}

/// 写像表 2: SDD `keyboardIntents` 9 語 → `Key` 列 (contixion の既定割当)。
#[must_use]
pub fn sdd_keyboard_intent_keys(intent: &str) -> &'static [Key] {
    match intent {
        "activate" => &[Key::Enter, Key::Character(' ')],
        "collapse" => &[Key::ArrowUp, Key::ArrowLeft],
        "decrement" => &[Key::ArrowDown, Key::ArrowLeft],
        "dismiss" => &[Key::Escape],
        "expand" => &[Key::ArrowDown, Key::ArrowRight],
        "increment" => &[Key::ArrowUp, Key::ArrowRight],
        "navigate-items" => &[
            Key::ArrowUp,
            Key::ArrowDown,
            Key::ArrowLeft,
            Key::ArrowRight,
            Key::Home,
            Key::End,
        ],
        "navigate-options" => &[Key::ArrowUp, Key::ArrowDown],
        "select-all" => &[Key::Character('a')],
        _ => &[],
    }
}

/// 写像表 3: SDD 状態の `communicates`, `blocksInteraction` → AccessKit 属性の解釈。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct AccessKitStateAttributes {
    pub disabled: bool,
    pub selected: bool,
    pub expanded: bool,
    pub toggled: bool,
    pub busy: bool,
    pub blocks_interaction: bool,
}

impl AccessKitStateAttributes {
    #[must_use]
    pub fn from_sdd_state(communicates: Option<&str>, blocks_interaction: bool) -> Self {
        let mut attrs = Self {
            blocks_interaction,
            disabled: blocks_interaction,
            ..Self::default()
        };
        if let Some(c) = communicates {
            match c {
                "disabled" => attrs.disabled = true,
                "selected" => attrs.selected = true,
                "expanded" => attrs.expanded = true,
                "toggled" => attrs.toggled = true,
                "busy" | "pending" => attrs.busy = true,
                _ => {}
            }
        }
        attrs
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_all_21_roles_mapped() {
        assert_eq!(SDD_STANDARD_ROLES.len(), 21);
        for role in SDD_STANDARD_ROLES {
            assert!(
                sdd_role_to_accesskit(role).is_some(),
                "SDD standard role '{role}' is not mapped to accesskit::Role"
            );
        }
    }

    #[test]
    fn toolbar_and_searchbox_roles_match_the_widget_roles() {
        assert!(sdd_role_matches_accesskit("toolbar", Role::Toolbar));
        assert!(sdd_role_matches_accesskit("toolbar", Role::RadioGroup));
        assert!(!sdd_role_matches_accesskit("toolbar", Role::Group));
        assert!(sdd_role_matches_accesskit("searchbox", Role::Search));
        assert!(!sdd_role_matches_accesskit("searchbox", Role::Button));
    }

    #[test]
    fn test_all_9_keyboard_intents_mapped() {
        assert_eq!(SDD_KEYBOARD_INTENTS.len(), 9);
        for intent in SDD_KEYBOARD_INTENTS {
            let keys = sdd_keyboard_intent_keys(intent);
            assert!(
                !keys.is_empty(),
                "SDD keyboard intent '{intent}' has no key mapping"
            );
        }
    }
}
