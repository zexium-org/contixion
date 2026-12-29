//! 候補の面・状態への送信・内部ドラッグの受け手。

use crate::widgets::host::DragPayload;
use crate::widgets::{
    ActionBar, ActionBarAction, ActionBarState, ActionButton, ActionButtonAction,
    ActionButtonState, ActionGroup, ActionGroupAction, ActionGroupState, ActionMenu,
    ActionMenuAction, ActionMenuState, Button, ButtonAction, ButtonGroup, ButtonGroupAction,
    ButtonGroupState, ButtonState, Combobox, ComboboxAction, ComboboxState, ContextMenu,
    ContextMenuAction, ContextMenuState, Dropzone, DropzoneAction, DropzoneState, LevelMeter,
    LevelMeterAction, LevelMeterState, Link, LinkAction, LinkState, ListView, ListViewAction,
    ListViewState, Menu, MenuAction, MenuBar, MenuBarAction, MenuBarState, MenuState, Picker,
    PickerAction, PickerState, RangeSlider, RangeSliderAction, RangeSliderState, ScrollView,
    ScrollViewAction, ScrollViewState, Slider, SliderAction, SliderState, SwatchGroup,
    SwatchGroupAction, SwatchGroupState, Table, TableAction, TableState, TreeView, TreeViewAction,
    TreeViewState,
};
use contixion_core::Reducer;
use std::fmt::Debug;

use super::*;

/// 開閉する候補の面を持つ欄。
pub trait Dropdown {
    fn is_open(&self) -> bool;
    fn toggle(&mut self);
    /// 候補 `label` を選んで確定する。
    fn commit(&mut self, label: String);
    /// 候補の面の基準にする項目。`None` は欄の全体。
    fn anchor_item(&self) -> Option<usize> {
        None
    }
}

impl Dropdown for PickerState {
    fn is_open(&self) -> bool {
        self.open
    }

    fn toggle(&mut self) {
        let _ = Picker.reduce(self, PickerAction::ToggleOpen);
    }

    fn commit(&mut self, label: String) {
        let _ = Picker.reduce(self, PickerAction::Select(label));
    }
}

impl Dropdown for ComboboxState {
    fn is_open(&self) -> bool {
        self.open
    }

    fn toggle(&mut self) {
        let _ = Combobox.reduce(self, ComboboxAction::ToggleOpen);
    }

    fn commit(&mut self, label: String) {
        let _ = Combobox.reduce(self, ComboboxAction::SetValue(label));
        self.toggle();
    }
}

/// 状態へ `Action` を送る。`reducer.reduce(&mut state, action)` の結果を捨てる。
pub trait Dispatch {
    type Action;

    fn send(&mut self, action: Self::Action);
}

macro_rules! impl_dispatch {
    ($($state:ident => $reducer:ident, $action:ident;)+) => {
        $(
            impl Dispatch for $state {
                type Action = $action;

                fn send(&mut self, action: $action) {
                    let _ = $reducer.reduce(self, action);
                }
            }
        )+
    };
}

impl_dispatch! {
    ActionBarState => ActionBar, ActionBarAction;
    ActionButtonState => ActionButton, ActionButtonAction;
    ActionGroupState => ActionGroup, ActionGroupAction;
    ActionMenuState => ActionMenu, ActionMenuAction;
    ButtonState => Button, ButtonAction;
    ButtonGroupState => ButtonGroup, ButtonGroupAction;
    ComboboxState => Combobox, ComboboxAction;
    ContextMenuState => ContextMenu, ContextMenuAction;
    DropzoneState => Dropzone, DropzoneAction;
    LevelMeterState => LevelMeter, LevelMeterAction;
    LinkState => Link, LinkAction;
    ListViewState => ListView, ListViewAction;
    MenuState => Menu, MenuAction;
    MenuBarState => MenuBar, MenuBarAction;
    PickerState => Picker, PickerAction;
    RangeSliderState => RangeSlider, RangeSliderAction;
    ScrollViewState => ScrollView, ScrollViewAction;
    SliderState => Slider, SliderAction;
    SwatchGroupState => SwatchGroup, SwatchGroupAction;
    TableState => Table, TableAction;
    TreeViewState => TreeView, TreeViewAction;
}

/// 内部ドラッグの荷を受ける部品。
pub trait DropTarget {
    /// 種類 `kind` の荷を受けるか。
    fn accepts(&self, kind: u32) -> bool;
    /// 種類 `kind` の荷が上へ入った。
    fn drag_enter(&mut self, kind: u32);
    /// 荷が上から外れた。
    fn drag_leave(&mut self);
    /// 種類 `kind` の荷が落とされた。
    fn drop_in(&mut self, kind: u32);
}

impl DropTarget for DropzoneState {
    fn accepts(&self, kind: u32) -> bool {
        self.can_accept(kind)
    }

    fn drag_enter(&mut self, kind: u32) {
        self.send(DropzoneAction::DragEnter(kind));
    }

    fn drag_leave(&mut self) {
        self.send(DropzoneAction::DragLeave);
    }

    fn drop_in(&mut self, kind: u32) {
        self.send(DropzoneAction::Drop(kind));
    }
}

/// 内部ドラッグの落とし先。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DragEnd<S> {
    /// 荷を受ける部品 `slot` が受理した。
    Accepted { slot: S, payload: DragPayload },
    /// 行を持つ部品 `slot` の行 `target` の上で離した。
    OverRow {
        slot: S,
        target: usize,
        payload: DragPayload,
    },
}

/// 押下・解放のうち、アプリだけが意味を持つ出来事。
#[derive(Debug, Clone, Copy)]
pub enum PointerEvent<S> {
    /// 行を持つ部品の押下。行の選択と内部ドラッグの開始は、アプリが `click_row` と `begin_row_drag` で行う。
    Rows(Hit<S>),
    /// 項目 `item` (`None` は部品全体) の押下。ライブラリが状態へ反映した後の通知。
    Item { slot: S, item: Option<usize> },
    /// 押下で `slot` の切替状態が変わった。
    Activated(S),
    /// 押下の解放が、`slot` の上で操作として受理された。
    Clicked(S),
    /// 内部ドラッグの落とし先。
    Dropped(DragEnd<S>),
}
