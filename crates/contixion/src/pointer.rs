//! ポインタ操作を、ウィジェットの種類によらず同じ呼び出しで扱う。

use std::f32::consts::TAU;

use contixion_core::Reducer;
use contixion_input::Key;
use contixion_layout::LayoutRect;

use crate::num::{f32_usize, usize_f32};
use crate::popup::Popup;
use crate::tokens::Scale;

use crate::widgets::{
    Accordion, AccordionAction, AccordionState, ActionBar, ActionBarAction, ActionBarState,
    ActionButtonAction, ActionMenu, ActionMenuAction, ActionMenuState, Breadcrumbs,
    BreadcrumbsAction, BreadcrumbsState, ButtonGroupState, Card, CardAction, CardState, Checkbox,
    CheckboxAction, CheckboxState, CloseButton, CloseButtonAction, CloseButtonState, ColorArea,
    ColorAreaAction, ColorAreaState, ColorSlider, ColorSliderAction, ColorSliderState, ColorWheel,
    ColorWheelAction, ColorWheelState, ContextMenu, ContextMenuAction, ContextMenuState, Dialog,
    DialogAction, DialogState, Menu, MenuAction, MenuBar, MenuBarAction, MenuBarState, MenuState,
    Meter, MeterAction, MeterState, NumberField, NumberFieldAction, NumberFieldState, Overlay,
    OverlayAction, OverlayState, Popover, PopoverAction, PopoverState, ProgressBar,
    ProgressBarAction, ProgressBarState, ProgressCircle, ProgressCircleAction, ProgressCircleState,
    Radio, RadioAction, RadioState, RangeSlider, RangeSliderAction, RangeSliderState, Search,
    SearchAction, SearchState, Sidenav, SidenavAction, SidenavState, Slider, SliderAction,
    SliderState, SplitView, SplitViewAction, SplitViewState, Swatch, SwatchAction, SwatchGroup,
    SwatchGroupAction, SwatchGroupState, SwatchState, Switch, SwitchAction, SwitchState, Table,
    TableAction, TableState, Tabs, TabsAction, TabsState, Toast, ToastAction, ToastState, Tooltip,
    TooltipAction, TooltipState, TopNav, TopNavAction, TopNavState, Tray, TrayAction, TrayState,
};

/// `origin` から幅 `extent` を `count` 等分した区画のうち、`position` を含む区画の添字。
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

/// 階層メニューを持つ面。`level` は階層、`index` はその階層の項目。
pub trait MenuSurface {
    fn hover(&mut self, level: usize, index: usize);
    fn activate(&mut self, level: usize, index: usize);
    fn key(&mut self, key: Key);
    /// 面を閉じる。閉じる概念を持たない面では何もしない。
    fn close(&mut self);
    /// 面が開いているか。開く概念を持たない面は `false`。
    fn is_open(&self) -> bool {
        false
    }
    /// 押下が面の一部として扱われる `item` か。外側の押下で閉じる判定に使う。
    fn owns(&self, _item: Option<usize>) -> bool {
        true
    }
    /// 面の外にある引き金の項目 `item` へのホバー。
    fn hover_trigger(&mut self, _item: usize) {}
    /// 面の外にある引き金の押下。`item` は押した項目。
    fn press_trigger(&mut self, _item: Option<usize>) {}
    /// 論理 px の位置 `at` で開く。位置で開く概念を持たない面では何もしない。
    fn open_at(&mut self, _at: [f32; 2]) {}
    /// 実行された項目のラベルを取り出す。
    fn take_label(&mut self) -> Option<String> {
        None
    }
    /// キー操作を受ける先頭の項目へフォーカスを置く。
    fn focus_first(&mut self) {}
    /// キー操作のフォーカスを外す。
    fn release_key(&mut self) {}
    /// 面の基準にする引き金の項目。`None` は引き金の全体。
    fn anchor_item(&self) -> Option<usize> {
        None
    }
    /// 開いている面の複製。描画を持たない面は `None`。
    fn popup(&self) -> Option<Popup> {
        None
    }
}

fn label_of(menu: &mut MenuState) -> Option<String> {
    let path = menu.take_activated()?;
    Some(
        menu.item(&path)
            .map_or_else(String::new, |item| item.label.clone()),
    )
}

impl MenuSurface for MenuState {
    fn popup(&self) -> Option<Popup> {
        Some(Popup::Options(self.clone()))
    }

    fn hover(&mut self, level: usize, index: usize) {
        let _ = Menu.reduce(self, MenuAction::Hover { level, index });
    }

    fn activate(&mut self, level: usize, index: usize) {
        let _ = Menu.reduce(self, MenuAction::Activate { level, index });
    }

    fn key(&mut self, key: Key) {
        let _ = Menu.reduce(self, MenuAction::Key(key));
    }

    fn close(&mut self) {}

    fn take_label(&mut self) -> Option<String> {
        label_of(self)
    }
}

impl MenuSurface for ContextMenuState {
    fn popup(&self) -> Option<Popup> {
        Some(Popup::Context(self.clone()))
    }

    fn hover(&mut self, level: usize, index: usize) {
        let action = ContextMenuAction::Menu(MenuAction::Hover { level, index });
        let _ = ContextMenu.reduce(self, action);
    }

    fn activate(&mut self, level: usize, index: usize) {
        let action = ContextMenuAction::Menu(MenuAction::Activate { level, index });
        let _ = ContextMenu.reduce(self, action);
    }

    fn key(&mut self, key: Key) {
        let _ = ContextMenu.reduce(self, ContextMenuAction::Menu(MenuAction::Key(key)));
    }

    fn close(&mut self) {
        let _ = ContextMenu.reduce(self, ContextMenuAction::Close);
    }

    fn is_open(&self) -> bool {
        self.open
    }

    fn owns(&self, item: Option<usize>) -> bool {
        item.is_some()
    }

    fn open_at(&mut self, at: [f32; 2]) {
        let _ = ContextMenu.reduce(self, ContextMenuAction::Open { at });
    }

    fn take_label(&mut self) -> Option<String> {
        label_of(&mut self.menu)
    }
}

impl MenuSurface for ActionMenuState {
    fn popup(&self) -> Option<Popup> {
        Some(Popup::Action(self.clone()))
    }

    fn hover(&mut self, level: usize, index: usize) {
        let action = ActionMenuAction::Menu(MenuAction::Hover { level, index });
        let _ = ActionMenu.reduce(self, action);
    }

    fn activate(&mut self, level: usize, index: usize) {
        let action = ActionMenuAction::Menu(MenuAction::Activate { level, index });
        let _ = ActionMenu.reduce(self, action);
    }

    fn key(&mut self, key: Key) {
        let _ = ActionMenu.reduce(self, ActionMenuAction::Key(key));
    }

    fn close(&mut self) {
        let _ = ActionMenu.reduce(self, ActionMenuAction::Popover(PopoverAction::Close));
    }

    fn is_open(&self) -> bool {
        self.popover.open
    }

    fn press_trigger(&mut self, _item: Option<usize>) {
        let action = ActionMenuAction::Button(ActionButtonAction::Click);
        let _ = ActionMenu.reduce(self, action);
    }

    fn take_label(&mut self) -> Option<String> {
        label_of(&mut self.menu)
    }
}

impl MenuSurface for MenuBarState {
    fn anchor_item(&self) -> Option<usize> {
        self.open
    }

    fn popup(&self) -> Option<Popup> {
        Some(Popup::Bar(self.clone()))
    }

    fn hover(&mut self, level: usize, index: usize) {
        let action = MenuBarAction::Menu(MenuAction::Hover { level, index });
        let _ = MenuBar.reduce(self, action);
    }

    fn activate(&mut self, level: usize, index: usize) {
        let action = MenuBarAction::Menu(MenuAction::Activate { level, index });
        let _ = MenuBar.reduce(self, action);
    }

    fn key(&mut self, key: Key) {
        let _ = MenuBar.reduce(self, MenuBarAction::Key(key));
    }

    fn close(&mut self) {
        let _ = MenuBar.reduce(self, MenuBarAction::Close);
    }

    fn is_open(&self) -> bool {
        self.open.is_some()
    }

    fn hover_trigger(&mut self, item: usize) {
        let _ = MenuBar.reduce(self, MenuBarAction::Hover(item));
    }

    fn press_trigger(&mut self, item: Option<usize>) {
        if let Some(index) = item {
            let _ = MenuBar.reduce(self, MenuBarAction::Open(index));
        }
    }

    fn take_label(&mut self) -> Option<String> {
        self.menus.iter_mut().find_map(|(_, menu)| label_of(menu))
    }

    fn focus_first(&mut self) {
        self.focused = Some(0);
    }

    fn release_key(&mut self) {
        self.focused = None;
    }
}

/// 右端の操作ボタンを押せる文字入力欄。
pub trait SidePress {
    /// 端のボタンが押された。`upper` は上半分。押下を消費したら `true`。
    fn press_side(&mut self, upper: bool) -> bool;
}

impl SidePress for SearchState {
    fn press_side(&mut self, _upper: bool) -> bool {
        let clearable = !self.input.text.is_empty();
        if clearable {
            let _ = Search.reduce(self, SearchAction::Clear);
        }
        clearable
    }
}

impl SidePress for NumberFieldState {
    fn press_side(&mut self, upper: bool) -> bool {
        let action = if upper {
            NumberFieldAction::StepUp
        } else {
            NumberFieldAction::StepDown
        };
        let _ = NumberField.reduce(self, action);
        true
    }
}

/// 押下の解放で状態が切り替わるウィジェット。
pub trait Activatable {
    fn activate(&mut self);
}

/// 領域内のポインタ位置から値が決まるウィジェット。
pub trait Draggable {
    /// 値を決める領域の項目。`None` はウィジェット全体。
    fn area_item(&self) -> Option<usize> {
        None
    }

    /// `area` は `area_item` が指す矩形、`[x, y]` はポインタ位置 (同じ単位)。
    fn drag_to(&mut self, area: LayoutRect, point: [f32; 2], scale: Scale);
}

macro_rules! impl_activatable {
    ($state:ty, $reducer:ident, $action:expr) => {
        impl Activatable for $state {
            fn activate(&mut self) {
                let _ = $reducer.reduce(self, $action);
            }
        }
    };
    ($state:ty, $reducer:ident, $action:ident, $open:ident => $on:ident, $off:ident) => {
        impl Activatable for $state {
            fn activate(&mut self) {
                let action = if self.$open {
                    $action::$on
                } else {
                    $action::$off
                };
                let _ = $reducer.reduce(self, action);
            }
        }
    };
}

impl_activatable!(CheckboxState, Checkbox, CheckboxAction::Toggle);
impl_activatable!(RadioState, Radio, RadioAction::Select);
impl_activatable!(SwitchState, Switch, SwitchAction::Toggle);
impl_activatable!(OverlayState, Overlay, OverlayAction::Toggle);
impl_activatable!(PopoverState, Popover, PopoverAction::Toggle);
impl_activatable!(TooltipState, Tooltip, TooltipAction::Toggle);
impl_activatable!(ActionBarState, ActionBar, ActionBarAction::Open);
impl_activatable!(CardState, Card, CardAction::ToggleSelected);
impl_activatable!(SwatchState, Swatch, SwatchAction::ToggleSelected);
impl_activatable!(CloseButtonState, CloseButton, CloseButtonAction::Click);
impl_activatable!(DialogState, Dialog, DialogAction, open => Dismiss, Open);
impl_activatable!(ToastState, Toast, ToastAction, open => Close, Open);
impl_activatable!(TrayState, Tray, TrayAction, open => Close, Open);

impl Draggable for ProgressBarState {
    fn drag_to(&mut self, area: LayoutRect, [x, _]: [f32; 2], _scale: Scale) {
        let (min, max) = (self.min_value, self.max_value);
        let value = f64::from(fraction(x, area.x, area.width)).mul_add(max - min, min);
        let _ = ProgressBar.reduce(self, ProgressBarAction::SetValue(Some(value)));
    }
}

impl Draggable for ProgressCircleState {
    fn drag_to(&mut self, area: LayoutRect, [x, y]: [f32; 2], _scale: Scale) {
        let value = f64::from(turn_at(&area, x, y));
        let _ = ProgressCircle.reduce(self, ProgressCircleAction::SetValue(Some(value)));
    }
}

impl Draggable for MeterState {
    fn drag_to(&mut self, area: LayoutRect, [x, _]: [f32; 2], _scale: Scale) {
        let _ = Meter.reduce(
            self,
            MeterAction::SetProgress(fraction(x, area.x, area.width) * 100.0),
        );
    }
}

impl Draggable for ColorAreaState {
    fn drag_to(&mut self, area: LayoutRect, [x, y]: [f32; 2], _scale: Scale) {
        let action = ColorAreaAction::SetCoordinates(
            fraction(x, area.x, area.width),
            1.0 - fraction(y, area.y, area.height),
        );
        let _ = ColorArea.reduce(self, action);
    }
}

impl Draggable for ColorSliderState {
    fn drag_to(&mut self, area: LayoutRect, [x, y]: [f32; 2], _scale: Scale) {
        let value = if self.is_vertical() {
            fraction(y, area.y, area.height)
        } else {
            fraction(x, area.x, area.width)
        };
        let _ = ColorSlider.reduce(self, ColorSliderAction::SetValue(value));
    }
}

impl Draggable for ColorWheelState {
    fn drag_to(&mut self, area: LayoutRect, [x, y]: [f32; 2], _scale: Scale) {
        let _ = ColorWheel.reduce(self, ColorWheelAction::SetHue(turn_at(&area, x, y) * 360.0));
    }
}

impl Draggable for SplitViewState {
    fn drag_to(&mut self, area: LayoutRect, [x, y]: [f32; 2], _scale: Scale) {
        let position = if self.horizontal {
            fraction(y, area.y, area.height)
        } else {
            fraction(x, area.x, area.width)
        };
        let _ = SplitView.reduce(self, SplitViewAction::SetPosition(position));
    }
}

impl Draggable for SliderState {
    /// 子の 2 番目 (序数 1) がトラック。
    fn area_item(&self) -> Option<usize> {
        Some(1)
    }

    fn drag_to(&mut self, area: LayoutRect, [x, _]: [f32; 2], _scale: Scale) {
        let (min, max, step) = (self.min_value, self.max_value, self.step);
        let raw = f64::from(fraction(x, area.x, area.width)).mul_add(max - min, min);
        let value = if step > 0.0 {
            ((raw - min) / step).round().mul_add(step, min)
        } else {
            raw
        };
        let _ = Slider.reduce(self, SliderAction::SetValue(value));
    }
}

impl Draggable for RangeSliderState {
    /// 子の 2 番目 (序数 1) が軌道。押下位置に近いつまみを選び、解放まで固定する。
    fn area_item(&self) -> Option<usize> {
        Some(1)
    }

    fn drag_to(&mut self, area: LayoutRect, [x, _]: [f32; 2], scale: Scale) {
        let ratio = self.ratio_at(fraction(x, area.x, area.width), scale);
        let handle = self.active.unwrap_or_else(|| self.handle_near(ratio));
        let value = self.value_at(ratio);
        let _ = RangeSlider.reduce(self, RangeSliderAction::Press(handle));
        let _ = RangeSlider.reduce(self, RangeSliderAction::set(handle, value));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const AREA: LayoutRect = LayoutRect {
        x: 10.0,
        y: 20.0,
        width: 100.0,
        height: 50.0,
    };

    #[test]
    fn fraction_is_clamped_and_safe_for_empty_extent() {
        assert_eq!(fraction(60.0, 10.0, 100.0), 0.5);
        assert_eq!(fraction(-5.0, 10.0, 100.0), 0.0);
        assert_eq!(fraction(500.0, 10.0, 100.0), 1.0);
        assert_eq!(fraction(5.0, 0.0, 0.0), 0.0);
    }

    #[test]
    fn equal_cell_splits_the_extent_and_rejects_the_outside() {
        assert_eq!(equal_cell(9.9, 10.0, 100.0, 4), None);
        assert_eq!(equal_cell(10.0, 10.0, 100.0, 4), Some(0));
        assert_eq!(equal_cell(34.9, 10.0, 100.0, 4), Some(0));
        assert_eq!(equal_cell(35.0, 10.0, 100.0, 4), Some(1));
        assert_eq!(equal_cell(109.9, 10.0, 100.0, 4), Some(3));
        assert_eq!(equal_cell(110.0, 10.0, 100.0, 4), None);
        assert_eq!(equal_cell(50.0, 10.0, 100.0, 0), None);
        assert_eq!(equal_cell(50.0, 10.0, 0.0, 4), None);
    }

    #[test]
    fn turn_runs_clockwise_from_the_top() {
        let (cx, cy) = (AREA.x + 50.0, AREA.y + 25.0);
        assert!((turn_at(&AREA, cx, cy - 10.0)).abs() < 1e-6);
        assert!((turn_at(&AREA, cx + 10.0, cy) - 0.25).abs() < 1e-6);
        assert!((turn_at(&AREA, cx, cy + 10.0) - 0.5).abs() < 1e-6);
    }
}
