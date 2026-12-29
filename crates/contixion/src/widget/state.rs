//! 状態の種類によらない操作の入口 `Widget` と各状態への実装。

use crate::item::{TAB_CLOSE, row_of};
use crate::pointer::{Activatable, Draggable, ItemInteractive, MenuSurface, Ordinal, SidePress};
use crate::text_edit::TextEdit;
use crate::virtual_list::{Rows, VirtualScroll};
use crate::widgets::TAB_CLOSE_PART;
use crate::widgets::{
    AccordionState, BreadcrumbsState, CardState, CheckboxState, CloseButtonState, ColorAreaState,
    ColorFieldState, ColorSliderState, ColorWheelState, DialogState, MeterState, NumberFieldState,
    OverlayState, PopoverState, ProgressBarState, ProgressCircleState, RadioState, SearchState,
    SidenavState, SplitViewState, SwatchState, SwitchState, TabsState, TextFieldState, ToastState,
    TooltipState, TopNavState, TrayState, View,
};
use crate::widgets::{
    ActionBarAction, ActionBarState, ActionButtonAction, ActionButtonState, ActionGroupAction,
    ActionGroupState, ActionMenuState, ButtonAction, ButtonGroupAction, ButtonGroupState,
    ButtonState, CloseButtonAction, ComboboxState, ContextMenuState, DropzoneState, Interactive,
    LinkAction, LinkState, ListViewState, MenuBarState, MenuState, PickerState, RangeSliderAction,
    RangeSliderState, ScrollViewState, SliderState, SwatchGroupState, TableState, TreeViewState,
};

use contixion_input::Input;

use super::*;

/// 状態の種類によらず、ホストが引く操作の入口。持たない操作は `None` / 何もしない。
pub trait Widget {
    fn interactive(&mut self) -> Option<&mut dyn Interactive> {
        None
    }
    fn activatable(&mut self) -> Option<&mut dyn Activatable> {
        None
    }
    fn draggable(&mut self) -> Option<&mut dyn Draggable> {
        None
    }
    fn ordinal(&mut self) -> Option<&mut dyn Ordinal> {
        None
    }
    fn item_interactive(&mut self) -> Option<&mut dyn ItemInteractive> {
        None
    }
    fn menu_surface(&mut self) -> Option<&mut dyn MenuSurface> {
        None
    }
    fn side_press(&mut self) -> Option<&mut dyn SidePress> {
        None
    }
    fn text_edit(&self) -> Option<&dyn TextEdit> {
        None
    }
    fn text_edit_mut(&mut self) -> Option<&mut dyn TextEdit> {
        None
    }
    fn dropdown(&self) -> Option<&dyn Dropdown> {
        None
    }
    fn dropdown_mut(&mut self) -> Option<&mut dyn Dropdown> {
        None
    }
    /// roving focus を持つ選択グループ。
    fn group(&self) -> Option<&ActionGroupState> {
        None
    }
    fn group_mut(&mut self) -> Option<&mut ActionGroupState> {
        None
    }
    fn scrollable(&mut self) -> Option<&mut dyn VirtualScroll> {
        None
    }
    fn rows(&mut self) -> Option<&mut dyn Rows> {
        None
    }
    fn drop_target(&mut self) -> Option<&mut dyn DropTarget> {
        None
    }
    /// 押下の解放が、ポインタの上で起きた。操作として受理したら `true`。
    fn clicked(&mut self) -> bool {
        false
    }
    /// ポインタが乗った (`true`) か、外れた (`false`)。
    fn hover(&mut self, _on: bool) {}
    /// 押下中 (`true`) か、解放した (`false`)。`item` は押した項目。
    fn hold(&mut self, _item: Option<usize>, _on: bool) {}
    /// 項目単位のホバー。`None` は解除。
    fn hover_item(&mut self, _item: Option<usize>) {}
    /// この状態が作った `view` のうち、項目ごとにヒット対象とする子の並び。項目を子として持たなければ `None`。
    fn item_children<'v>(&self, _view: &'v mut View) -> Option<&'v mut Vec<View>> {
        None
    }
    /// 項目ごとの子へ、項目の序数から作る `tag` を付ける。入れ子の項目を持つ状態は上書きする。
    fn tag_items(&self, view: &mut View, tag: &dyn Fn(Option<usize>) -> u32) {
        if let Some(items) = self.item_children(view) {
            for (index, item) in items.iter_mut().enumerate() {
                item.target = Some(tag(Some(index)));
            }
        }
    }
    /// フォーカス中のキー・文字入力。消費したら `true`。
    fn key(&mut self, _input: &Input) -> bool {
        false
    }
}

macro_rules! impl_widget {
    (@ interactive) => {
        fn interactive(&mut self) -> Option<&mut dyn Interactive> {
            Some(self)
        }
    };
    (@ activatable) => {
        fn activatable(&mut self) -> Option<&mut dyn Activatable> {
            Some(self)
        }
    };
    (@ draggable) => {
        fn draggable(&mut self) -> Option<&mut dyn Draggable> {
            Some(self)
        }
    };
    (@ ordinal) => {
        fn ordinal(&mut self) -> Option<&mut dyn Ordinal> {
            Some(self)
        }
    };
    (@ item_interactive) => {
        fn item_interactive(&mut self) -> Option<&mut dyn ItemInteractive> {
            Some(self)
        }
        fn hover_item(&mut self, item: Option<usize>) {
            ItemInteractive::set_item_hovered(self, item);
        }
        fn hold(&mut self, item: Option<usize>, on: bool) {
            ItemInteractive::set_item_active(self, item.filter(|_| on));
        }
    };
    (@ menu_surface) => {
        fn menu_surface(&mut self) -> Option<&mut dyn MenuSurface> {
            Some(self)
        }
    };
    (@ side_press) => {
        fn side_press(&mut self) -> Option<&mut dyn SidePress> {
            Some(self)
        }
    };
    (@ text_edit) => {
        fn text_edit(&self) -> Option<&dyn TextEdit> {
            Some(self)
        }
        fn text_edit_mut(&mut self) -> Option<&mut dyn TextEdit> {
            Some(self)
        }
    };
    (@ dropdown) => {
        fn dropdown(&self) -> Option<&dyn Dropdown> {
            Some(self)
        }
        fn dropdown_mut(&mut self) -> Option<&mut dyn Dropdown> {
            Some(self)
        }
    };
    (@ scrollable) => {
        fn scrollable(&mut self) -> Option<&mut dyn VirtualScroll> {
            Some(self)
        }
    };
    (@ rows) => {
        fn rows(&mut self) -> Option<&mut dyn Rows> {
            Some(self)
        }
    };
    (@ drop_target) => {
        fn drop_target(&mut self) -> Option<&mut dyn DropTarget> {
            Some(self)
        }
    };
    (@ item_children) => {
        fn item_children<'v>(&self, view: &'v mut View) -> Option<&'v mut Vec<View>> {
            Some(&mut view.children)
        }
    };
    (@ click_button) => {
        fn clicked(&mut self) -> bool {
            let accepts = self.accepts_activation();
            if accepts {
                self.send(ButtonAction::Click);
            }
            accepts
        }
    };
    (@ click_action_button) => {
        fn clicked(&mut self) -> bool {
            let accepts = self.accepts_activation();
            if accepts {
                self.send(ActionButtonAction::ToggleSelected);
                self.send(ActionButtonAction::Click);
            }
            accepts
        }
    };
    (@ click_link) => {
        fn clicked(&mut self) -> bool {
            self.send(LinkAction::Click);
            true
        }
    };
    (@ hover) => {
        fn hover(&mut self, on: bool) {
            Interactive::set_hovered(self, on);
        }
    };
    (@ hold_active) => {
        fn hold(&mut self, _item: Option<usize>, on: bool) {
            Interactive::set_active(self, on);
        }
    };
    (@ hold_focus) => {
        fn hold(&mut self, _item: Option<usize>, on: bool) {
            Interactive::set_focused(self, on);
        }
    };
    ($($state:ty { $($capability:ident),* $(,)? })+) => {
        $(
            impl Widget for $state {
                $( impl_widget!(@ $capability); )*
            }
        )+
    };
}
pub(super) use impl_widget;

impl_widget! {
    ButtonState { interactive, hover, hold_active, click_button }
    ActionButtonState { interactive, hover, hold_active, click_action_button }
    LinkState { interactive, hover, hold_active, click_link }
    CardState { interactive, activatable, hover, hold_active }
    CloseButtonState { interactive, activatable, hover, hold_active }
    SliderState { interactive, draggable, hover, hold_active, item_children }
    SearchState { interactive, hover, hold_active, text_edit, side_press }
    ScrollViewState { interactive, hover, scrollable }
    TextFieldState { interactive, hover, text_edit }
    CheckboxState { interactive, activatable, hover }
    RadioState { interactive, activatable, hover }
    SwitchState { interactive, activatable, hover }
    NumberFieldState { interactive, hover, draggable, text_edit, side_press }
    PickerState { interactive, hover, dropdown }
    ComboboxState { interactive, hover, text_edit, dropdown }
    ColorAreaState { interactive, draggable, hold_focus }
    ColorSliderState { interactive, draggable, hold_focus }
    ColorWheelState { interactive, draggable, hold_focus }
    SplitViewState { interactive, draggable, hold_focus }
    ColorFieldState { interactive, text_edit }
    OverlayState { activatable }
    PopoverState { activatable }
    TooltipState { activatable }
    DialogState { activatable }
    ToastState { activatable }
    TrayState { activatable }
    SwatchState { activatable }
    SwatchGroupState { ordinal, item_children }
    ProgressBarState { draggable }
    ProgressCircleState { draggable }
    MeterState { draggable }
    MenuState { ordinal, menu_surface, item_children }
    AccordionState { ordinal, item_interactive, item_children }
    BreadcrumbsState { ordinal, item_interactive, item_children }
    SidenavState { ordinal, item_interactive, item_children }
    TableState { ordinal, scrollable, rows }
    TopNavState { ordinal, item_children }
    ContextMenuState { menu_surface }
    ActionMenuState { menu_surface }
    MenuBarState { menu_surface, item_children }
    DropzoneState { drop_target }
}

/// 縦置きと控えめな表示では項目が根の子、それ以外では一覧の子。
impl Widget for TabsState {
    impl_widget!(@ ordinal);

    fn tag_items(&self, view: &mut View, tag: &dyn Fn(Option<usize>) -> u32) {
        /// 項目の中の閉じる印を、その項目の閉じる番号にする。
        fn tag_close(view: &mut View, target: u32) {
            if view.target == Some(TAB_CLOSE_PART) {
                view.target = Some(target);
            }
            for child in &mut view.children {
                tag_close(child, target);
            }
        }
        if let Some(items) = self.item_children(view) {
            for (index, item) in items.iter_mut().enumerate() {
                item.target = Some(tag(Some(index)));
                tag_close(item, tag(Some(TAB_CLOSE + index)));
            }
        }
    }

    fn item_children<'v>(&self, view: &'v mut View) -> Option<&'v mut Vec<View>> {
        if self.is_vertical() || self.quiet {
            Some(&mut view.children)
        } else {
            view.children.first_mut().map(|list| &mut list.children)
        }
    }
}

impl Widget for ListViewState {
    fn scrollable(&mut self) -> Option<&mut dyn VirtualScroll> {
        Some(self)
    }

    fn rows(&mut self) -> Option<&mut dyn Rows> {
        Some(self)
    }
}

impl Widget for TreeViewState {
    fn scrollable(&mut self) -> Option<&mut dyn VirtualScroll> {
        Some(self)
    }

    fn rows(&mut self) -> Option<&mut dyn Rows> {
        Some(self)
    }

    fn hover_item(&mut self, item: Option<usize>) {
        Rows::hover(self, item.and_then(row_of));
    }

    fn hold(&mut self, item: Option<usize>, on: bool) {
        Rows::press(self, item.and_then(row_of).filter(|_| on));
    }
}

impl Widget for RangeSliderState {
    impl_widget!(@ item_children);

    fn interactive(&mut self) -> Option<&mut dyn Interactive> {
        Some(self)
    }

    fn draggable(&mut self) -> Option<&mut dyn Draggable> {
        Some(self)
    }

    fn hover(&mut self, on: bool) {
        Interactive::set_hovered(self, on);
    }

    fn hold(&mut self, _item: Option<usize>, on: bool) {
        if !on {
            self.send(RangeSliderAction::Release);
        }
    }
}

impl Widget for ActionGroupState {
    impl_widget!(@ item_children);

    fn group(&self) -> Option<&ActionGroupState> {
        Some(self)
    }

    fn group_mut(&mut self) -> Option<&mut ActionGroupState> {
        Some(self)
    }

    fn hover_item(&mut self, item: Option<usize>) {
        for index in 0..self.items.len() {
            let action = ActionButtonAction::SetHovered(item == Some(index));
            self.send(ActionGroupAction::Item { index, action });
        }
    }
}

impl Widget for ButtonGroupState {
    impl_widget!(@ item_children);
    impl_widget!(@ ordinal);

    fn hover_item(&mut self, item: Option<usize>) {
        for index in 0..self.items.len() {
            let action = ButtonAction::SetHovered(item == Some(index));
            self.send(ButtonGroupAction::Item { index, action });
        }
    }
}

impl Widget for ActionBarState {
    impl_widget!(@ item_children);

    fn activatable(&mut self) -> Option<&mut dyn Activatable> {
        Some(self)
    }

    fn ordinal(&mut self) -> Option<&mut dyn Ordinal> {
        Some(self)
    }

    fn hover_item(&mut self, item: Option<usize>) {
        let close = CloseButtonAction::SetHovered(item == Some(0));
        self.send(ActionBarAction::CloseButton(close));
    }

    fn hold(&mut self, item: Option<usize>, on: bool) {
        if item == Some(0) {
            self.send(ActionBarAction::CloseButton(CloseButtonAction::SetActive(
                on,
            )));
        }
    }
}
