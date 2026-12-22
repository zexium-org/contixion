//! `ActionGroup` ウィジェット (SDD 準拠)。`ToggleButtonGroup` と `ActionButtonGroup` (S2) は同じ状態型と Reducer を使い、
//! `selects` の既定値だけが異なる。
//!
//! 項目は `ActionButtonState` (F9)。選択は `Selection<usize>` が所有し、項目の `selected` は描画時に導出する。
//! フォーカスは `focused_index` が所有し、項目の `focused` は描画時に導出する。
//!
//! roving focus: 進行方向のキーで `focused_index` を有効な項目へ移す。端では止まる (SDD `traversal.wrap` は偽)。
//! disabled 項目は飛ばす。
//!
//! `overflowMode` が `collapse` のとき、末尾に overflow ボタンを描き、`ToggleOverflowMenu` で項目の
//! メニューを開閉する (`is_menu_open` が `aria-expanded`、ボタンは `aria-haspopup="menu"`)。
//! 幅に収まる項目数の判定は行わず、全項目とボタンを描き、メニューにも全項目を入れる。
//! 水平は `ArrowRight` / `ArrowLeft`、`vertical` は `ArrowDown` / `ArrowUp`。`Home` / `End` は最初と最後の有効項目。
//!
//! `compact` の外観: 項目間を 0 px にし、隣接する角の丸めを 0 にする。丸めは先頭項目の先端側と末尾項目の終端側だけに残す
//! (`Paint` の角丸は [左上, 右上, 右下, 左下] の 4 値)。

use std::ops::{Deref, DerefMut};

use crate::tokens::{Scale, Theme, token_by_name};
use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_design_data::components::{
    ActionGroupDensity, ActionGroupOptions, ActionGroupOrientation, ActionGroupOverflowMode,
    ActionGroupPart, ActionGroupSize,
};
use contixion_icons::IconName;
use contixion_input::{Key, Modifiers};

use crate::action_button::{ActionButton, ActionButtonAction, ActionButtonState};
use crate::common::{Size, resolve_length_or};
use crate::menu::{MenuItemData, MenuState};
use crate::selection::{Selection, SelectionAction, SelectionMode};
use crate::view::View;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActionGroupState {
    pub options: ActionGroupOptions,
    pub items: Vec<ActionButtonState>,
    pub selection: Selection<usize>,
    pub focused_index: Option<usize>,
    /// overflow メニューが開いているか (`collapse` のときだけ意味を持つ)。
    pub is_menu_open: bool,
}

impl Deref for ActionGroupState {
    type Target = ActionGroupOptions;
    fn deref(&self) -> &Self::Target {
        &self.options
    }
}

impl DerefMut for ActionGroupState {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.options
    }
}

impl ActionGroupState {
    /// `selects` を指定して作る。既定は `SelectionMode::None`。
    #[must_use]
    pub fn new(selects: SelectionMode) -> Self {
        let opts = ActionGroupOptions {
            enable_selection: !matches!(selects, SelectionMode::None),
            ..Default::default()
        };
        Self {
            options: opts,
            items: Vec::new(),
            selection: Selection::new(selects),
            focused_index: None,
            is_menu_open: false,
        }
    }

    /// `ToggleButtonGroup` (S2)。`selects` の既定は `Single` で、選択済みの項目の再押下で解除する
    /// (S2 の `disallowEmptySelection` の既定は偽)。
    #[must_use]
    pub fn toggle_button_group() -> Self {
        let mut group = Self::new(SelectionMode::Single);
        group.selection = Selection::new(SelectionMode::Single).with_single_deselect(true);
        group.options.allows_empty_selection = true;
        group
    }

    /// `ActionButtonGroup` (S2)。選択のないただの並び。
    #[must_use]
    pub fn action_button_group() -> Self {
        Self::new(SelectionMode::None)
    }

    #[must_use]
    pub fn with_item(mut self, item: ActionButtonState) -> Self {
        self.items.push(item);
        self
    }

    #[must_use]
    pub const fn with_compact(mut self, compact: bool) -> Self {
        self.options.density = if compact {
            ActionGroupDensity::Compact
        } else {
            ActionGroupDensity::Regular
        };
        self
    }

    #[must_use]
    pub const fn with_justified(mut self, justified: bool) -> Self {
        self.options.is_justified = justified;
        self
    }

    #[must_use]
    pub const fn with_vertical(mut self, vertical: bool) -> Self {
        self.options.orientation = if vertical {
            ActionGroupOrientation::Vertical
        } else {
            ActionGroupOrientation::Horizontal
        };
        self
    }

    #[must_use]
    pub const fn with_quiet(mut self, quiet: bool) -> Self {
        self.options.is_quiet = quiet;
        self
    }

    #[must_use]
    pub const fn with_emphasized(mut self, emphasized: bool) -> Self {
        self.options.is_emphasized = emphasized;
        self
    }

    #[must_use]
    pub fn with_size(mut self, size: impl Into<ActionGroupSize>) -> Self {
        self.options.size = size.into();
        self
    }

    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.options.is_disabled = disabled;
        self
    }

    #[must_use]
    pub const fn with_overflow_mode(mut self, mode: ActionGroupOverflowMode) -> Self {
        self.options.overflow_mode = mode;
        self
    }

    /// `overflowMode` が `collapse` か。
    #[must_use]
    pub const fn is_overflow_collapse(&self) -> bool {
        matches!(
            self.options.overflow_mode,
            ActionGroupOverflowMode::Collapse
        )
    }

    /// overflow ボタンの `aria-expanded` に対応する開閉状態。
    #[must_use]
    pub const fn aria_expanded(&self) -> bool {
        self.is_menu_open
    }

    /// overflow ボタンの `aria-haspopup`。
    #[must_use]
    pub const fn aria_haspopup(&self) -> &'static str {
        "menu"
    }

    /// overflow ボタンの役割。
    #[must_use]
    pub const fn overflow_button_role(&self) -> Role {
        Role::Button
    }

    /// overflow メニュー (SDD の `menu` 合成)。全項目を入れ、選択と無効を写す。
    #[must_use]
    pub fn overflow_menu(&self) -> MenuState {
        let mut menu = MenuState::new();
        menu.items = self
            .items
            .iter()
            .enumerate()
            .map(|(index, item)| {
                let mut entry = MenuItemData::new(item.label.clone().unwrap_or_default());
                entry.disabled = item.is_disabled || self.is_disabled;
                entry.selected = self.selection.contains(&index);
                entry
            })
            .collect();
        menu.selected_index = self.selection.selected().first().copied();
        menu
    }

    #[must_use]
    pub const fn is_compact(&self) -> bool {
        matches!(self.options.density, ActionGroupDensity::Compact)
    }

    #[must_use]
    pub const fn is_vertical(&self) -> bool {
        matches!(self.options.orientation, ActionGroupOrientation::Vertical)
    }

    #[must_use]
    pub fn is_selected(&self, index: usize) -> bool {
        self.selection.contains(&index)
    }

    /// 項目間の間隔。`compact` は 0。それ以外は `s` が `spacing-75`、他が `spacing-100`。
    #[must_use]
    pub fn gap(&self, scale: Scale) -> f32 {
        if self.is_compact() {
            return 0.0;
        }
        let (name, fallback) = match self.options.size {
            ActionGroupSize::S => ("spacing-75", 4.0),
            ActionGroupSize::M | ActionGroupSize::L | ActionGroupSize::Xl => ("spacing-100", 8.0),
        };
        resolve_length_or(token_by_name(name), Theme::Light, scale, fallback)
    }

    /// `selects` に応じたグループの役割。`single` は radiogroup、それ以外は toolbar。
    #[must_use]
    pub const fn role(&self) -> Role {
        match self.selection.mode() {
            SelectionMode::Single => Role::RadioGroup,
            SelectionMode::None | SelectionMode::Multiple => Role::Toolbar,
        }
    }

    #[must_use]
    pub const fn accesskit_role(&self) -> Role {
        self.role()
    }

    /// `selects` に応じた項目の役割。`single` は radio、`multiple` は checkbox、`none` は button。
    #[must_use]
    pub const fn item_role(&self) -> Role {
        match self.selection.mode() {
            SelectionMode::Single => Role::RadioButton,
            SelectionMode::Multiple => Role::CheckBox,
            SelectionMode::None => Role::Button,
        }
    }

    /// `compact` の項目の角丸 [左上, 右上, 右下, 左下]。先頭項目の始端側と末尾項目の終端側だけを丸める。
    const fn joined_radii(&self, radius: f32, index: usize, last: usize) -> [f32; 4] {
        let lead = if index == 0 { radius } else { 0.0 };
        let trail = if index == last { radius } else { 0.0 };
        if self.is_vertical() {
            [lead, lead, trail, trail]
        } else {
            [lead, trail, trail, lead]
        }
    }

    fn is_enabled(&self, index: usize) -> bool {
        !self.is_disabled && self.items.get(index).is_some_and(|item| !item.is_disabled)
    }

    fn enabled_indexes(&self) -> Vec<usize> {
        (0..self.items.len())
            .filter(|&index| self.is_enabled(index))
            .collect()
    }

    /// `focused_index` から `step` 方向の次の有効項目。端では止まる (SDD `traversal.wrap` は偽) ため、
    /// 先に有効項目が無ければ `None`。`focused_index` が `None` のとき、`Next` は先頭側、`Prev` は末尾側から探す。
    fn neighbor(&self, step: Step) -> Option<usize> {
        let order = self.enabled_indexes();
        let current = self
            .focused_index
            .and_then(|focused| order.iter().position(|&index| index == focused));
        let next = match (step, current) {
            (Step::Next, Some(position)) => position.checked_add(1),
            (Step::Next, None) => Some(0),
            (Step::Prev, Some(position)) => position.checked_sub(1),
            (Step::Prev, None) => order.len().checked_sub(1),
        }?;
        order.get(next).copied()
    }

    fn select(&mut self, index: usize, modifiers: Modifiers) {
        if !self.is_enabled(index) {
            return;
        }
        self.focused_index = Some(index);
        let order = self.enabled_indexes();
        self.selection.apply(
            SelectionAction::Click {
                key: index,
                modifiers,
            },
            &order,
        );
    }

    fn handle_key(&mut self, key: Key) {
        if key == Key::Escape {
            self.is_menu_open = false;
            return;
        }
        let (next, prev) = if self.is_vertical() {
            (Key::ArrowDown, Key::ArrowUp)
        } else {
            (Key::ArrowRight, Key::ArrowLeft)
        };
        let target = if key == next {
            self.neighbor(Step::Next)
        } else if key == prev {
            self.neighbor(Step::Prev)
        } else {
            match key {
                Key::Home => self.enabled_indexes().first().copied(),
                Key::End => self.enabled_indexes().last().copied(),
                Key::Enter | Key::Character(' ') => {
                    if let Some(index) = self.focused_index {
                        self.select(index, Modifiers::default());
                    }
                    None
                }
                _ => None,
            }
        };
        if let Some(index) = target {
            self.focused_index = Some(index);
        }
    }

    fn forward(&mut self, index: usize, action: ActionButtonAction) {
        match action {
            ActionButtonAction::SetFocused(true) => {
                if self.is_enabled(index) {
                    self.focused_index = Some(index);
                }
            }
            ActionButtonAction::SetFocused(false) => {
                if self.focused_index == Some(index) {
                    self.focused_index = None;
                }
            }
            ActionButtonAction::SetHovered(_) | ActionButtonAction::SetActive(_) => {
                if let Some(item) = self.items.get_mut(index) {
                    let _ = ActionButton.reduce(item, action);
                }
            }
            ActionButtonAction::ToggleSelected | ActionButtonAction::Click => {}
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum Step {
    Next,
    Prev,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActionGroupAction {
    /// 項目の hover / active / focus。選択に関わる `ToggleSelected` と `Click` は無視する。
    Item {
        index: usize,
        action: ActionButtonAction,
    },
    /// 項目の押下。選択規則は `SelectionAction::Click`。
    Select {
        index: usize,
        modifiers: Modifiers,
    },
    SelectAll,
    Clear,
    Key(Key),
    /// overflow ボタンの押下。`collapse` で有効なときだけメニューを開閉する。
    ToggleOverflowMenu,
    /// メニューを閉じる要求 (SDD `dismiss` / `menu.dismiss`)。開いているときだけ閉じる。
    DismissOverflowMenu,
}

#[derive(Debug, Default, Clone, Copy)]
pub struct ActionGroup;

impl Reducer for ActionGroup {
    type State = ActionGroupState;
    type Action = ActionGroupAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        if state.is_disabled && !matches!(action, ActionGroupAction::DismissOverflowMenu) {
            return Effect::none();
        }
        match action {
            ActionGroupAction::Item { index, action } => state.forward(index, action),
            ActionGroupAction::Select { index, modifiers } => state.select(index, modifiers),
            ActionGroupAction::SelectAll => {
                let order = state.enabled_indexes();
                state.selection.apply(SelectionAction::SelectAll, &order);
            }
            ActionGroupAction::Clear => {
                let order = state.enabled_indexes();
                state.selection.apply(SelectionAction::Clear, &order);
            }
            ActionGroupAction::Key(key) => state.handle_key(key),
            ActionGroupAction::ToggleOverflowMenu => {
                if state.is_overflow_collapse() {
                    state.is_menu_open = !state.is_menu_open;
                }
            }
            ActionGroupAction::DismissOverflowMenu => {
                if state.is_overflow_collapse() {
                    state.is_menu_open = false;
                }
            }
        }
        Effect::none()
    }
}

impl ActionGroupState {
    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let last = self.items.len().saturating_sub(1);
        let items = self.items.iter().enumerate().map(|(index, item)| {
            let mut button = item.clone();
            button.options.size = Size::from(self.options.size).into();
            button.options.is_quiet = self.is_quiet;
            button.options.is_emphasized = self.is_emphasized;
            button.options.is_selected = self.selection.contains(&index);
            button.focused = self.focused_index == Some(index);
            button.options.is_disabled |= self.is_disabled;
            let radius = button.corner_radius(scale);
            let mut view = button.view(theme, scale);
            if self.is_justified {
                view = view.grow(1.0);
            }
            if self.is_compact() && !self.is_quiet {
                view = view.radii(self.joined_radii(radius, index, last));
            }
            view
        });
        let group = if self.is_vertical() {
            View::column()
        } else {
            View::row()
        }
        .target(ActionGroupPart::Container as u32);
        let mut group = group.gap(self.gap(scale)).with_all(items);
        if self.is_overflow_collapse() {
            let mut button = ActionButtonState::new().with_icon(IconName::More);
            button.options.size = Size::from(self.options.size).into();
            button.options.is_quiet = self.is_quiet;
            button.options.is_emphasized = self.is_emphasized;
            button.options.is_selected = self.is_menu_open;
            button.options.is_disabled = self.is_disabled;
            group = group.with(button.view(theme, scale));
        }
        let group = if self.is_justified {
            group.grow(1.0)
        } else {
            group
        };
        if self.is_overflow_collapse() && self.is_menu_open {
            // 開いているメニューを組の下に組む。浮かせる配置はホストの層が行う。
            View::column()
                .gap(4.0)
                .with(group)
                .with(self.overflow_menu().view(theme, scale))
        } else {
            group
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
