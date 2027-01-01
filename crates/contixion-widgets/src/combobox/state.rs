use std::ops::{Deref, DerefMut};

use accesskit::{HasPopup, Node as AccessNode, NodeId as AccessNodeId, Role};
use contixion_design_data::components::{ComboBoxMenuTrigger, ComboBoxOptions};
use contixion_icons::IconName;
use contixion_input::TextInputState;

use crate::common::{Size, resolve_length_or};
use crate::menu::{MenuItemData, MenuState};
use crate::tokens::{Scale, Theme, TokenName};
use crate::view;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ComboboxItem {
    pub label: String,
    pub is_disabled: bool,
    pub icon: Option<IconName>,
    pub description: Option<String>,
}

impl ComboboxItem {
    #[must_use]
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            is_disabled: false,
            icon: None,
            description: None,
        }
    }

    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.is_disabled = disabled;
        self
    }

    #[must_use]
    pub const fn with_icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    #[must_use]
    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }
}

impl From<&str> for ComboboxItem {
    fn from(label: &str) -> Self {
        Self::new(label)
    }
}

impl From<String> for ComboboxItem {
    fn from(label: String) -> Self {
        Self::new(label)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ComboboxState {
    pub options: ComboBoxOptions,
    pub input: TextInputState,
    pub items: Vec<ComboboxItem>,
    pub highlighted: Option<usize>,
    pub placeholder: String,
    pub open: bool,
    pub quiet: bool,
    pub hovered: bool,
    pub focused: bool,
}

impl Default for ComboboxState {
    fn default() -> Self {
        // SDD defaults to `true`, which contradicts empty input.
        let options = ComboBoxOptions {
            is_populated: false,
            ..ComboBoxOptions::default()
        };
        Self {
            options,
            input: TextInputState::default(),
            items: Vec::new(),
            highlighted: None,
            placeholder: String::new(),
            open: false,
            quiet: false,
            hovered: false,
            focused: false,
        }
    }
}

impl Deref for ComboboxState {
    type Target = ComboBoxOptions;
    fn deref(&self) -> &Self::Target {
        &self.options
    }
}

impl DerefMut for ComboboxState {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.options
    }
}

impl ComboboxState {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn height(&self, scale: Scale) -> f32 {
        let size = Size::from(self.options.size);
        let tok = match size {
            Size::S => TokenName::ComponentHeight75,
            Size::M => TokenName::ComponentHeight100,
            Size::L => TokenName::ComponentHeight200,
            Size::XL => TokenName::ComponentHeight300,
        };
        resolve_length_or(
            Some(tok),
            Theme::Light,
            scale,
            match size {
                Size::S => 24.0,
                Size::M => 32.0,
                Size::L => 40.0,
                Size::XL => 48.0,
            },
        )
    }

    #[must_use]
    pub fn with_value(value: impl Into<String>) -> Self {
        let mut state = Self {
            input: TextInputState::with_text(value),
            ..Self::default()
        };
        state.sync_populated();
        state
    }

    #[must_use]
    pub fn with_placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    #[must_use]
    pub fn with_items<I, S>(mut self, items: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<ComboboxItem>,
    {
        self.items = items.into_iter().map(Into::into).collect();
        self
    }

    #[must_use]
    pub fn with_item(mut self, item: ComboboxItem) -> Self {
        self.items.push(item);
        self
    }

    #[must_use]
    pub const fn with_read_only(mut self, read_only: bool) -> Self {
        self.options.is_read_only = read_only;
        if read_only {
            self.open = false;
            self.highlighted = None;
        }
        self
    }

    #[must_use]
    pub const fn is_read_only(&self) -> bool {
        self.options.is_read_only
    }

    #[must_use]
    pub const fn with_menu_trigger(mut self, trigger: ComboBoxMenuTrigger) -> Self {
        self.options.menu_trigger = trigger;
        self
    }

    #[must_use]
    pub fn value(&self) -> &str {
        &self.input.text
    }

    #[must_use]
    pub const fn is_populated(&self) -> bool {
        self.options.is_populated
    }

    pub(super) fn sync_populated(&mut self) {
        self.options.is_populated = !self.input.text.is_empty();
    }

    #[must_use]
    pub fn matches(&self) -> Vec<usize> {
        let query = self.input.text.to_lowercase();
        self.items
            .iter()
            .enumerate()
            .filter(|(_, item)| query.is_empty() || item.label.to_lowercase().contains(&query))
            .map(|(index, _)| index)
            .collect()
    }

    #[must_use]
    pub fn navigable(&self) -> Vec<usize> {
        self.matches()
            .into_iter()
            .filter(|&index| !self.items[index].is_disabled)
            .collect()
    }

    pub(super) fn highlighted_for_value(&self) -> Option<usize> {
        self.items
            .iter()
            .position(|item| item.label == self.value() && !item.is_disabled)
    }

    #[must_use]
    pub fn menu(&self) -> MenuState {
        let matches = self.matches();
        let mut menu = MenuState::new();
        menu.items = matches
            .iter()
            .map(|&index| {
                let item = &self.items[index];
                let mut entry = MenuItemData::new(item.label.clone());
                entry.disabled = item.is_disabled;
                entry.icon = item.icon;
                entry.selected = item.label == self.value();
                entry
            })
            .collect();
        menu.focused = self
            .highlighted
            .and_then(|index| matches.iter().position(|&m| m == index));
        menu.selected_index = matches
            .iter()
            .position(|&index| self.items[index].label == self.value());
        menu
    }

    pub(super) fn close(&mut self) {
        self.open = false;
        self.highlighted = None;
    }

    pub(super) fn select(&mut self, index: usize) {
        if let Some(item) = self.items.get(index).filter(|item| !item.is_disabled) {
            self.input = TextInputState::with_text(item.label.clone());
            self.sync_populated();
            self.open = false;
            self.highlighted = Some(index);
        }
    }

    pub(super) fn navigate(&mut self, forward: bool) {
        let matches = self.navigable();
        if matches.is_empty() {
            self.open = true;
            self.highlighted = None;
            return;
        }
        if !self.open {
            self.open = true;
            self.highlighted = if forward {
                matches.first().copied()
            } else {
                matches.last().copied()
            };
            return;
        }
        let position = self
            .highlighted
            .and_then(|index| matches.iter().position(|&m| m == index));
        let next = match (position, forward) {
            (None, true) => matches.first().copied(),
            (None, false) => matches.last().copied(),
            (Some(at), true) => matches.get(at + 1).copied().or(self.highlighted),
            (Some(at), false) => at
                .checked_sub(1)
                .and_then(|at| matches.get(at).copied())
                .or(self.highlighted),
        };
        self.highlighted = next;
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::ComboBox
    }

    #[must_use]
    pub const fn aria_expanded(&self) -> bool {
        self.open
    }

    #[must_use]
    pub const fn aria_haspopup(&self) -> &'static str {
        "listbox"
    }

    #[must_use]
    pub const fn aria(&self) -> view::Aria {
        view::Aria::new(Role::ComboBox)
            .expanded(self.aria_expanded())
            .has_popup(HasPopup::Listbox)
    }

    #[must_use]
    pub fn accesskit_node(&self, popup: Option<AccessNodeId>) -> AccessNode {
        self.aria().accesskit_node(popup)
    }
}
