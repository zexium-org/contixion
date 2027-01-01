//! Dropdown surfaces, dispatch to state and internal drag targets.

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

pub trait Dropdown {
    fn is_open(&self) -> bool;
    fn toggle(&mut self);
    fn commit(&mut self, label: String);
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

pub trait DropTarget {
    fn accepts(&self, kind: u32) -> bool;
    fn drag_enter(&mut self, kind: u32);
    fn drag_leave(&mut self);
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DragEnd<S> {
    Accepted {
        slot: S,
        payload: DragPayload,
    },
    OverRow {
        slot: S,
        target: usize,
        payload: DragPayload,
    },
}

#[derive(Debug, Clone, Copy)]
pub enum PointerEvent<S> {
    /// The app starts selection and row drag with `click_row` and `begin_row_drag`.
    Rows(Hit<S>),
    /// Sent after the library has applied the press to the state.
    Item {
        slot: S,
        item: Option<usize>,
    },
    Activated(S),
    Clicked(S),
    Dropped(DragEnd<S>),
}
