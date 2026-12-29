//! Picker ウィジェット (SDD 準拠)。欄は `combobox`、`open` が `aria-expanded` に対応する。
//!
//! `Activate` (欄の押下) は閉じているときだけ開く。開いているときの再押下では閉じない (SDD の遷移に
//! 開いた状態からの `activate` がない)。閉じるのは `Dismiss` と、項目の選択 (`selectAndClose`)。
//! `NavigateNext` / `NavigatePrevious` は閉じていれば開き、開いていれば有効な項目へ移る (端では止まる)。
//! 選択は単一で、空を許さない。`ToggleOpen` はホストが明示的に開閉するための従来の操作。

use std::ops::{Deref, DerefMut};

use crate::tokens::{Scale, Theme, TokenName};
use accesskit::{HasPopup, Node as AccessNode, NodeId as AccessNodeId, Role};
use contixion_core::{Effect, Reducer};
pub use contixion_design_data::components::PickerOptions;
use contixion_input::Key;

use crate::common::{Size, resolve_length_or};
use crate::menu::{MenuItemData, MenuState};

#[derive(Debug, Clone, PartialEq, Default)]
pub struct PickerState {
    pub options: PickerOptions,
    pub open: bool,
    pub hovered: bool,
    pub focused: bool,
    /// メニューの項目。SDD の `items` は生成されないため、ここが保持する。
    pub items: Vec<MenuItemData>,
    /// 開いているメニューで指している項目。
    pub focused_index: Option<usize>,
}

impl Deref for PickerState {
    type Target = PickerOptions;
    fn deref(&self) -> &Self::Target {
        &self.options
    }
}

impl DerefMut for PickerState {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.options
    }
}

impl PickerState {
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
    pub const fn role(&self) -> Role {
        Role::ComboBox
    }

    /// `aria-expanded` に対応する開閉状態。
    #[must_use]
    pub const fn aria_expanded(&self) -> bool {
        self.open
    }

    /// 欄の `aria-haspopup`。開くのは項目のメニュー (`MenuState` の面)。
    #[must_use]
    pub const fn aria_haspopup(&self) -> &'static str {
        "menu"
    }

    /// 欄の注釈。`view` の欄と `accesskit_node` の両方がこれを使う。
    #[must_use]
    pub const fn aria(&self) -> view::Aria {
        view::Aria::new(Role::ComboBox)
            .expanded(self.aria_expanded())
            .has_popup(HasPopup::Menu)
    }

    /// 欄の AccessKit ノード。`popup` は開いているメニューの `NodeId`
    /// (`aria-controls`)。閉じている・メニューが無いときは `None` を渡す。
    #[must_use]
    pub fn accesskit_node(&self, popup: Option<AccessNodeId>) -> AccessNode {
        self.aria().accesskit_node(popup)
    }

    #[must_use]
    pub fn with_item(mut self, item: MenuItemData) -> Self {
        self.items.push(item);
        self
    }

    /// 選択中の項目の添字。値とラベルが一致する項目、無ければ `selected` の項目。
    #[must_use]
    pub fn selected_index(&self) -> Option<usize> {
        self.value
            .as_ref()
            .and_then(|value| self.items.iter().position(|item| &item.label == value))
            .or_else(|| self.items.iter().position(|item| item.selected))
    }

    fn enabled(&self) -> Vec<usize> {
        self.items
            .iter()
            .enumerate()
            .filter(|(_, item)| item.is_focusable())
            .map(|(index, _)| index)
            .collect()
    }

    /// 開き、選択中の項目 (無ければ先頭の有効項目) を指す。
    fn open_menu(&mut self) {
        self.open = true;
        self.focused_index = self
            .selected_index()
            .filter(|&index| self.items[index].is_focusable())
            .or_else(|| self.enabled().first().copied());
    }

    /// 有効な項目へ 1 つ移る。端では止まる (SDD `traversal.wrap` は偽)。
    fn step(&mut self, forward: bool) {
        let order = self.enabled();
        let current = self
            .focused_index
            .and_then(|focused| order.iter().position(|&index| index == focused));
        let next = match (forward, current) {
            (true, Some(position)) => position.saturating_add(1).min(order.len() - 1),
            (true, None) => 0,
            (false, Some(position)) => position.saturating_sub(1),
            (false, None) => order.len().saturating_sub(1),
        };
        self.focused_index = order.get(next).copied();
    }

    /// `index` を選んで閉じる (SDD `selectAndClose`)。無効な項目は選ばない。
    fn choose(&mut self, index: usize) {
        if !self
            .items
            .get(index)
            .is_some_and(MenuItemData::is_focusable)
        {
            return;
        }
        for (i, item) in self.items.iter_mut().enumerate() {
            item.selected = i == index;
        }
        self.options.value = Some(self.items[index].label.clone());
        self.focused_index = Some(index);
        self.open = false;
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PickerAction {
    Select(String),
    /// 欄の押下。閉じているときだけ開く。
    Activate,
    /// 閉じる要求 (`Escape`、外側の押下など)。開いているときだけ閉じる。
    Dismiss,
    /// 次へ移る。閉じていれば開く。
    NavigateNext,
    /// 前へ移る。閉じていれば開く。
    NavigatePrevious,
    /// `index` の項目を選んで閉じる。
    ActivateItem(usize),
    /// `ArrowDown` / `ArrowUp` は移動、`Escape` は `Dismiss`、`Enter` / `Space` は開くか選択する。
    Key(Key),
    ToggleOpen,
    SetHovered(bool),
    SetFocused(bool),
    SetDisabled(bool),
}

#[derive(Debug, Default, Clone, Copy)]
pub struct Picker;

contixion_widgets_core::impl_interactive!(PickerState, Picker, PickerAction {
    set_hovered => SetHovered,
    set_focused => SetFocused,
});

impl Reducer for Picker {
    type State = PickerState;
    type Action = PickerAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        if state.is_disabled && !matches!(action, PickerAction::SetDisabled(_)) {
            return Effect::none();
        }
        match action {
            PickerAction::Select(val) => {
                for item in &mut state.items {
                    item.selected = item.label == val;
                }
                state.options.value = Some(val);
                state.open = false;
            }
            PickerAction::Activate => {
                if !state.open {
                    state.open_menu();
                }
            }
            PickerAction::Dismiss => state.open = false,
            PickerAction::NavigateNext => {
                if state.open {
                    state.step(true);
                } else {
                    state.open_menu();
                }
            }
            PickerAction::NavigatePrevious => {
                if state.open {
                    state.step(false);
                } else {
                    state.open_menu();
                    if state.selected_index().is_none() {
                        state.focused_index = state.enabled().last().copied();
                    }
                }
            }
            PickerAction::ActivateItem(index) => state.choose(index),
            PickerAction::Key(key) => match key {
                Key::ArrowDown => {
                    return Picker.reduce(state, PickerAction::NavigateNext);
                }
                Key::ArrowUp => {
                    return Picker.reduce(state, PickerAction::NavigatePrevious);
                }
                Key::Escape => state.open = false,
                Key::Enter | Key::Character(' ') => {
                    if state.open {
                        if let Some(index) = state.focused_index {
                            state.choose(index);
                        }
                    } else {
                        state.open_menu();
                    }
                }
                Key::Home if state.open => {
                    state.focused_index = state.enabled().first().copied();
                }
                Key::End if state.open => {
                    state.focused_index = state.enabled().last().copied();
                }
                _ => {}
            },
            PickerAction::ToggleOpen => {
                state.open = !state.open;
            }
            PickerAction::SetHovered(h) => {
                state.hovered = h;
            }
            PickerAction::SetFocused(f) => {
                state.focused = f;
            }
            PickerAction::SetDisabled(d) => {
                state.options.is_disabled = d;
            }
        }
        Effect::none()
    }
}

use crate::infield_button::InfieldButtonState;
use crate::view::{self, View};

impl PickerState {
    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let field = self.field_view(theme, scale);
        if !self.open || self.items.is_empty() {
            return field;
        }
        // 開いている間は項目のメニューを欄の下に組む。浮かせる配置はホストの層が行う。
        let mut menu = MenuState::new();
        menu.items = self.items.clone();
        menu.focused = self.focused_index;
        menu.selected_index = self.selected_index();
        View::column()
            .gap(4.0)
            .with(field)
            .with(menu.view(theme, scale))
    }

    /// 候補の面を含まない欄だけの `View`。面をホストの層で浮かせる場合に使う。
    #[must_use]
    pub fn field_view(&self, theme: Theme, scale: Scale) -> View {
        let size = Size::from(self.options.size);
        let style = view::FieldStyle {
            size,
            height: self.height(scale),
            disabled: self.is_disabled,
            quiet: self.is_quiet,
            hovered: self.hovered,
            focused: self.focused || self.open,
            ..view::FieldStyle::default()
        };
        let value = self.value.as_deref().unwrap_or_default();
        view::field(theme, scale, &style)
            .aria(self.aria())
            .with(
                view::field_text(
                    value,
                    self.placeholder.as_deref().unwrap_or("Select an option"),
                    size,
                    self.is_disabled,
                    theme,
                    scale,
                )
                .grow(1.0),
            )
            .with(
                InfieldButtonState::picker()
                    .with_size(size)
                    .with_disabled(self.is_disabled)
                    .field_view(theme, scale),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> PickerState {
        PickerState::new()
            .with_item(MenuItemData::new("One"))
            .with_item(MenuItemData::new("Two").with_disabled(true))
            .with_item(MenuItemData::new("Three"))
    }

    fn act(state: &mut PickerState, action: PickerAction) {
        let _ = Picker.reduce(state, action);
    }

    #[test]
    fn activate_opens_and_does_not_toggle_close() {
        let mut state = fixture();
        act(&mut state, PickerAction::Activate);
        assert!(state.open && state.aria_expanded());
        assert_eq!(state.focused_index, Some(0));
        act(&mut state, PickerAction::Activate);
        assert!(state.open);
        act(&mut state, PickerAction::Dismiss);
        assert!(!state.open);
    }

    #[test]
    fn aria_wiring_reaches_view_and_accesskit_node() {
        let mut state = fixture();
        assert_eq!(state.aria_haspopup(), "menu");
        let closed = state.view(Theme::Light, Scale::Desktop);
        assert_eq!(closed.aria, Some(state.aria()));
        assert_eq!(closed.aria.and_then(|a| a.expanded), Some(false));
        let node = state.accesskit_node(None);
        assert_eq!(node.role(), Role::ComboBox);
        assert_eq!(node.is_expanded(), Some(false));
        assert_eq!(node.has_popup(), Some(HasPopup::Menu));
        assert!(node.controls().is_empty());

        act(&mut state, PickerAction::Activate);
        let open = state.view(Theme::Light, Scale::Desktop);
        // 欄 (先頭の子) が expanded、メニューの面が Menu として注釈される。
        assert_eq!(open.children[0].aria.and_then(|a| a.expanded), Some(true));
        assert_eq!(open.children[1].aria.map(|a| a.role), Some(Role::Menu));
        let popup = AccessNodeId(7);
        let node = state.accesskit_node(Some(popup));
        assert_eq!(node.is_expanded(), Some(true));
        assert_eq!(node.controls(), [popup]);
    }

    #[test]
    fn navigate_opens_then_moves_without_wrapping() {
        let mut state = fixture();
        act(&mut state, PickerAction::NavigateNext);
        assert_eq!((state.open, state.focused_index), (true, Some(0)));
        act(&mut state, PickerAction::NavigateNext);
        assert_eq!(state.focused_index, Some(2));
        act(&mut state, PickerAction::NavigateNext);
        assert_eq!(state.focused_index, Some(2));
        act(&mut state, PickerAction::NavigatePrevious);
        assert_eq!(state.focused_index, Some(0));
    }

    #[test]
    fn navigate_previous_from_closed_opens_at_last() {
        let mut state = fixture();
        act(&mut state, PickerAction::NavigatePrevious);
        assert_eq!((state.open, state.focused_index), (true, Some(2)));
    }

    #[test]
    fn choose_selects_and_closes() {
        let mut state = fixture();
        act(&mut state, PickerAction::Activate);
        act(&mut state, PickerAction::Key(Key::ArrowDown));
        act(&mut state, PickerAction::Key(Key::Enter));
        assert!(!state.open);
        assert_eq!(state.value.as_deref(), Some("Three"));
        assert_eq!(state.selected_index(), Some(2));
        // 開き直すと選択中の項目を指す。
        act(&mut state, PickerAction::Activate);
        assert_eq!(state.focused_index, Some(2));
    }

    #[test]
    fn disabled_item_is_not_chosen_and_disabled_picker_ignores_activate() {
        let mut state = fixture();
        act(&mut state, PickerAction::ActivateItem(1));
        assert_eq!(state.value, None);
        act(&mut state, PickerAction::SetDisabled(true));
        act(&mut state, PickerAction::Activate);
        assert!(!state.open);
    }
}
