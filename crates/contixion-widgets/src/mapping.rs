//! SDD accessibility and key mapping tables (§22.5): role, keyboard intents and state attributes.

use accesskit::Role;
use contixion_input::Key;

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

/// Table 1: SDD `role` (21 standard plus platform custom roles) to `accesskit::Role`.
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

/// Table 2: SDD `keyboardIntents` to `Key`s (contixion defaults).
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

/// Table 3: SDD state `communicates` / `blocksInteraction` to AccessKit attributes.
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
