use contixion_core::Reducer;

use crate::num::{f32_usize, usize_f32};
use crate::widgets::{
    Accordion, AccordionAction, AccordionState, ActionBar, ActionBarAction, ActionBarState,
    Breadcrumbs, BreadcrumbsAction, BreadcrumbsState, ButtonGroupState, CloseButtonAction, Menu,
    MenuAction, MenuState, Sidenav, SidenavAction, SidenavState, SwatchGroup, SwatchGroupAction,
    SwatchGroupState, Table, TableAction, TableState, Tabs, TabsAction, TabsState, TopNav,
    TopNavAction, TopNavState,
};
use contixion_layout::LayoutRect;
use std::f32::consts::TAU;

/// 区間の外、`count == 0`、空の区間は `None`。
#[must_use]
pub fn equal_cell(position: f32, origin: f32, extent: f32, count: usize) -> Option<usize> {
    let offset = position - origin;
    if count == 0 || !(0.0..extent).contains(&offset) {
        return None;
    }
    Some(f32_usize(offset / extent * usize_f32(count)).min(count - 1))
}

/// `start` から `extent` の区間での `value` の位置。0 から 1 に収める。
#[must_use]
pub const fn fraction(value: f32, start: f32, extent: f32) -> f32 {
    if extent > 0.0 {
        ((value - start) / extent).clamp(0.0, 1.0)
    } else {
        0.0
    }
}

/// 矩形の中心から見た (`x`, `y`) の向き。真上が 0、時計回りに 1 周で 1。
#[must_use]
pub fn turn_at(r: &LayoutRect, x: f32, y: f32) -> f32 {
    let (cx, cy) = (r.x + r.width / 2.0, r.y + r.height / 2.0);
    ((x - cx).atan2(cy - y) / TAU).rem_euclid(1.0)
}

/// `Breadcrumbs` の子 (項目と区切りの交互) の `ordinal` が指す項目。区切りは `None`。
#[must_use]
pub const fn crumb_index(ordinal: usize) -> Option<usize> {
    let item = ordinal / 2;
    if ordinal == item * 2 {
        Some(item)
    } else {
        None
    }
}

/// `Accordion` の子 (見出しと、開いた項目の本文 2 つ) の `ordinal` が指す項目。本文は `None`。
#[must_use]
pub fn accordion_item(state: &AccordionState, ordinal: usize) -> Option<usize> {
    let mut at = 0;
    for item in 0..state.items.len() {
        if at == ordinal {
            return Some(item);
        }
        at += if state.open_indexes.contains(&item) {
            3
        } else {
            2
        };
    }
    None
}

/// 子の序数で項目を選ぶウィジェット。
pub trait Ordinal {
    fn select_ordinal(&mut self, ordinal: usize);
}

impl Ordinal for MenuState {
    fn select_ordinal(&mut self, ordinal: usize) {
        let _ = Menu.reduce(self, MenuAction::Select(ordinal));
    }
}

impl Ordinal for ButtonGroupState {
    /// 範囲内の項目を、最後に押された項目として記録する。
    fn select_ordinal(&mut self, ordinal: usize) {
        if ordinal < self.items.len() {
            self.clicked = Some(ordinal);
        }
    }
}

impl Ordinal for SwatchGroupState {
    /// 選択済みの色見本なら解除し、そうでなければ選ぶ。
    fn select_ordinal(&mut self, ordinal: usize) {
        let action = match self.items.get(ordinal).map(|item| item.value.clone()) {
            Some(value) if self.selected.as_ref() == Some(&value) => {
                SwatchGroupAction::ClearSelection
            }
            Some(value) => SwatchGroupAction::Select(value),
            None => return,
        };
        let _ = SwatchGroup.reduce(self, action);
    }
}

impl Ordinal for ActionBarState {
    /// 序数 0 が閉じるボタン。
    fn select_ordinal(&mut self, ordinal: usize) {
        if ordinal == 0 {
            let action = ActionBarAction::CloseButton(CloseButtonAction::Click);
            let _ = ActionBar.reduce(self, action);
        }
    }
}

impl Ordinal for SidenavState {
    fn select_ordinal(&mut self, ordinal: usize) {
        let _ = Sidenav.reduce(self, SidenavAction::Select(ordinal));
    }
}

impl Ordinal for TopNavState {
    fn select_ordinal(&mut self, ordinal: usize) {
        let _ = TopNav.reduce(self, TopNavAction::Select(ordinal));
    }
}

impl Ordinal for AccordionState {
    fn select_ordinal(&mut self, ordinal: usize) {
        if let Some(item) = accordion_item(self, ordinal) {
            let _ = Accordion.reduce(self, AccordionAction::Toggle(item));
        }
    }
}

impl Ordinal for BreadcrumbsState {
    fn select_ordinal(&mut self, ordinal: usize) {
        if let Some(item) = crumb_index(ordinal) {
            let _ = Breadcrumbs.reduce(self, BreadcrumbsAction::Select(item));
        }
    }
}

impl Ordinal for TableState {
    fn select_ordinal(&mut self, ordinal: usize) {
        if ordinal < self.row_count {
            let action = if self.selection.contains(&ordinal) {
                TableAction::DeselectRow(ordinal)
            } else {
                TableAction::SelectRow(ordinal)
            };
            let _ = Table.reduce(self, action);
        }
    }
}

impl Ordinal for TabsState {
    fn select_ordinal(&mut self, ordinal: usize) {
        if self.items.get(ordinal).is_some_and(|tab| !tab.disabled) {
            let _ = Tabs.reduce(self, TabsAction::SelectTab(ordinal));
        }
    }
}

/// 子の序数で、項目単位のホバーと押下を受けるウィジェット。`None` は解除。
pub trait ItemInteractive {
    fn set_item_hovered(&mut self, ordinal: Option<usize>);
    fn set_item_active(&mut self, ordinal: Option<usize>);
}

impl ItemInteractive for AccordionState {
    fn set_item_hovered(&mut self, ordinal: Option<usize>) {
        let item = ordinal.and_then(|ordinal| accordion_item(self, ordinal));
        let _ = Accordion.reduce(self, AccordionAction::SetHovered(item));
    }

    fn set_item_active(&mut self, ordinal: Option<usize>) {
        let item = ordinal.and_then(|ordinal| accordion_item(self, ordinal));
        let _ = Accordion.reduce(self, AccordionAction::SetActive(item));
    }
}

impl ItemInteractive for BreadcrumbsState {
    fn set_item_hovered(&mut self, ordinal: Option<usize>) {
        let item = ordinal.and_then(crumb_index);
        let _ = Breadcrumbs.reduce(self, BreadcrumbsAction::SetHovered(item));
    }

    fn set_item_active(&mut self, ordinal: Option<usize>) {
        let item = ordinal.and_then(crumb_index);
        let _ = Breadcrumbs.reduce(self, BreadcrumbsAction::SetActive(item));
    }
}

impl ItemInteractive for SidenavState {
    fn set_item_hovered(&mut self, ordinal: Option<usize>) {
        let _ = Sidenav.reduce(self, SidenavAction::SetHovered(ordinal));
    }

    fn set_item_active(&mut self, ordinal: Option<usize>) {
        let _ = Sidenav.reduce(self, SidenavAction::SetActive(ordinal));
    }
}
