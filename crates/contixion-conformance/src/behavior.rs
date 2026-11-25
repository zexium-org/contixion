//! 挙動テスト。仕様表の操作列をウィジェットの Reducer へ適用し、状態を照合する。

use std::collections::BTreeSet;

use contixion_core::Reducer;
use contixion_widgets::{
    Accordion, AccordionAction, AccordionState, ActionBar, ActionBarAction, ActionBarState,
    ActionButton, ActionButtonAction, ActionButtonState, ActionGroup, ActionGroupAction,
    ActionGroupState, Avatar, AvatarAction, AvatarState, Breadcrumbs, BreadcrumbsAction,
    BreadcrumbsState, Button, ButtonAction, ButtonGroup, ButtonGroupAction, ButtonGroupState,
    ButtonState, Card, CardAction, CardState, Checkbox, CheckboxAction, CheckboxState, CloseButton,
    CloseButtonAction, CloseButtonState, ColorArea, ColorAreaAction, ColorAreaState, ColorSlider,
    ColorSliderAction, ColorSliderState, ColorWheel, ColorWheelAction, ColorWheelState, Combobox,
    ComboboxAction, ComboboxState, Dialog, DialogAction, DialogState, Dropzone, DropzoneAction,
    DropzoneState, FocusMove, Key, Link, LinkAction, LinkState, ListView, ListViewAction,
    ListViewState, Menu, MenuAction, MenuItemData, MenuState, Meter, MeterAction, MeterState,
    MeterVariant, Modifiers, NumberField, NumberFieldAction, NumberFieldState, Picker,
    PickerAction, PickerState, Popover, PopoverAction, PopoverState, ProgressBar,
    ProgressBarAction, ProgressBarState, ProgressCircle, ProgressCircleAction, ProgressCircleState,
    Radio, RadioAction, RadioState, RangeHandle, RangeSlider, RangeSliderAction, RangeSliderState,
    ScrollAxes, ScrollAxis, ScrollDir, ScrollView, ScrollViewAction, ScrollViewState, Search,
    SearchAction, SearchState, SelectionMode, Sidenav, SidenavAction, SidenavState, Slider,
    SliderAction, SliderState, Swatch, SwatchAction, SwatchGroup, SwatchGroupAction,
    SwatchGroupState, SwatchState, Switch, SwitchAction, SwitchState, Table, TableAction,
    TableState, Tabs, TabsAction, TabsState, TextField, TextFieldAction, TextFieldState, Toast,
    ToastAction, ToastState, Tooltip, TooltipAction, TooltipState, Tray, TrayAction, TrayState,
    TreeRowMeta, TreeView, TreeViewAction, TreeViewState,
};
use contixion_widgets_extras::{
    ActionMenu, ActionMenuAction, ActionMenuState, ColorField, ColorFieldAction, ColorFieldState,
    ContextMenu, ContextMenuAction, ContextMenuState, LevelMeter, LevelMeterAction,
    LevelMeterState, MenuBar, MenuBarAction, MenuBarState, Overlay, OverlayAction, OverlayState,
    SplitView, SplitViewAction, SplitViewState, TopNav, TopNavAction, TopNavState,
};

use contixion_widgets::{
    AlertBanner, AlertBannerAction, AlertBannerState, AlertDialog, AlertDialogAction,
    AlertDialogState, Coachmark, CoachmarkAction, CoachmarkState, ColorHandle, ColorHandleAction,
    ColorHandleState, ColorLoupe, ColorLoupeAction, ColorLoupeState, ContextualHelp,
    ContextualHelpAction, ContextualHelpState, IconName, InfieldButton, InfieldButtonAction,
    InfieldButtonKind, InfieldButtonState, Tags, TagsAction, TagsState, Thumbnail, ThumbnailAction,
    ThumbnailState,
};
use contixion_widgets_extras::{
    FieldGroup, FieldGroupAction, FieldGroupLayout, FieldGroupState, Modal, ModalAction, ModalKind,
    ModalState, Underlay, UnderlayAction, UnderlayState,
};

use crate::schema::{BehaviorFailure, BehaviorTest, Spec};

fn behavior_button(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut btn = Button;
    let mut state = ButtonState::new("Test");
    if let Some(d) = b.initial.get("disabled")
        && d == "true"
    {
        state.options.is_disabled = true;
    }

    for action_str in &b.sequence {
        match action_str.as_str() {
            "SetHovered(true)" => {
                btn.reduce(&mut state, ButtonAction::SetHovered(true));
            }
            "SetHovered(false)" => {
                btn.reduce(&mut state, ButtonAction::SetHovered(false));
            }
            "SetActive(true)" => {
                btn.reduce(&mut state, ButtonAction::SetActive(true));
            }
            "SetActive(false)" => {
                btn.reduce(&mut state, ButtonAction::SetActive(false));
            }
            "Click" => {
                btn.reduce(&mut state, ButtonAction::Click);
            }
            _ => {}
        }
    }

    for exp in &b.expected {
        if exp == "hovered=true" && !state.hovered {
            failures.push(BehaviorFailure {
                name: b.name.clone(),
                message: "期待値: hovered=true, 実際: false".to_string(),
            });
        }
        if exp == "hovered=false" && state.hovered {
            failures.push(BehaviorFailure {
                name: b.name.clone(),
                message: "期待値: hovered=false, 実際: true".to_string(),
            });
        }
        if exp == "active=false" && state.active {
            failures.push(BehaviorFailure {
                name: b.name.clone(),
                message: "期待値: active=false, 実際: true".to_string(),
            });
        }
    }
}

fn behavior_action_button(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut ab = ActionButton;
    let mut state = ActionButtonState::new();
    for action_str in &b.sequence {
        if action_str == "ToggleSelected" {
            ab.reduce(&mut state, ActionButtonAction::ToggleSelected);
        }
    }
    for exp in &b.expected {
        if exp == "selected=true" && !state.is_selected {
            failures.push(BehaviorFailure {
                name: b.name.clone(),
                message: "期待値: selected=true, 実際: false".to_string(),
            });
        }
    }
}

fn behavior_link(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut link = Link;
    let mut state = LinkState::new("Test", "/");
    for action_str in &b.sequence {
        if action_str == "SetHovered(true)" {
            link.reduce(&mut state, LinkAction::SetHovered(true));
        }
    }
    for exp in &b.expected {
        if exp == "hovered=true" && !state.hovered {
            failures.push(BehaviorFailure {
                name: b.name.clone(),
                message: "期待値: hovered=true, 実際: false".to_string(),
            });
        }
    }
}

fn behavior_progress_bar(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut pb = ProgressBar;
    let mut state = ProgressBarState::new();
    for action_str in &b.sequence {
        if action_str == "SetValue(Some(0.75))" {
            pb.reduce(&mut state, ProgressBarAction::SetValue(Some(0.75)));
        }
    }
    for exp in &b.expected {
        if exp == "value=0.75" && state.value != Some(0.75) {
            failures.push(BehaviorFailure {
                name: b.name.clone(),
                message: format!("期待値: value=0.75, 実際: {:?}", state.value),
            });
        }
    }
}

fn behavior_progress_circle(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut pc = ProgressCircle;
    let mut state = ProgressCircleState::new();
    for action_str in &b.sequence {
        if action_str == "SetValue(Some(0.5))" {
            pc.reduce(&mut state, ProgressCircleAction::SetValue(Some(0.5)));
        }
    }
    for exp in &b.expected {
        if exp == "value=0.5" && state.value != Some(0.5) {
            failures.push(BehaviorFailure {
                name: b.name.clone(),
                message: format!("期待値: value=0.5, 実際: {:?}", state.value),
            });
        }
    }
}

fn behavior_checkbox(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut cb = Checkbox;
    let mut state = CheckboxState::new("Test");
    for action_str in &b.sequence {
        if action_str == "Toggle" {
            cb.reduce(&mut state, CheckboxAction::Toggle);
        }
    }
    for exp in &b.expected {
        if exp == "checked=true" && !state.is_selected {
            failures.push(BehaviorFailure {
                name: b.name.clone(),
                message: "期待値: checked=true, 実際: false".to_string(),
            });
        }
    }
}

fn behavior_radio(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut radio = Radio;
    let mut state = RadioState::new("Test");
    for action_str in &b.sequence {
        if action_str == "Select" {
            radio.reduce(&mut state, RadioAction::Select);
        }
    }
    for exp in &b.expected {
        if exp == "checked=true" && !state.is_selected {
            failures.push(BehaviorFailure {
                name: b.name.clone(),
                message: "期待値: checked=true, 実際: false".to_string(),
            });
        }
    }
}

fn behavior_switch(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut sw = Switch;
    let mut state = SwitchState::new("Test");
    for action_str in &b.sequence {
        if action_str == "Toggle" {
            sw.reduce(&mut state, SwitchAction::Toggle);
        }
    }
    for exp in &b.expected {
        if exp == "checked=true" && !state.is_selected {
            failures.push(BehaviorFailure {
                name: b.name.clone(),
                message: "期待値: checked=true, 実際: false".to_string(),
            });
        }
    }
}

fn behavior_slider(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut sl = Slider;
    let mut state = SliderState::new("Test");
    for action_str in &b.sequence {
        if action_str == "StepUp" {
            sl.reduce(&mut state, SliderAction::StepUp);
        }
    }
    for exp in &b.expected {
        if exp == "value=1.0" && (state.value() - 1.0).abs() > 0.001 {
            failures.push(BehaviorFailure {
                name: b.name.clone(),
                message: format!("期待値: value=1.0, 実際: {}", state.value()),
            });
        }
    }
}

fn behavior_text_field(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut tf = TextField;
    let mut state = TextFieldState::new("");
    for action_str in &b.sequence {
        if action_str == "SetText(hello)" {
            tf.reduce(&mut state, TextFieldAction::SetText("hello".to_string()));
        }
    }
    for exp in &b.expected {
        if exp == "text=hello" && state.input.text != "hello" {
            failures.push(BehaviorFailure {
                name: b.name.clone(),
                message: format!("期待値: text=hello, 実際: {}", state.input.text),
            });
        }
    }
}

fn behavior_search(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut s = Search;
    let mut state = SearchState::new("");
    for action_str in &b.sequence {
        if action_str == "SetText(test)" {
            s.reduce(&mut state, SearchAction::SetText("test".to_string()));
        } else if action_str == "Clear" {
            s.reduce(&mut state, SearchAction::Clear);
        }
    }
    for exp in &b.expected {
        if exp == "text=" && !state.input.text.is_empty() {
            failures.push(BehaviorFailure {
                name: b.name.clone(),
                message: format!("期待値: text=, 実際: {}", state.input.text),
            });
        }
    }
}

fn behavior_number_field(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut nf = NumberField;
    let mut state = NumberFieldState::new(Some(0.0));
    for action_str in &b.sequence {
        if action_str == "StepUp" {
            nf.reduce(&mut state, NumberFieldAction::StepUp);
        }
    }
    for exp in &b.expected {
        if exp == "value=1.0" && state.value != Some(1.0) {
            failures.push(BehaviorFailure {
                name: b.name.clone(),
                message: format!("期待値: value=1.0, 実際: {:?}", state.value),
            });
        }
    }
}

fn behavior_overlay(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut overlay = Overlay;
    let mut state = OverlayState::new();
    for action_str in &b.sequence {
        if action_str == "Open" {
            overlay.reduce(&mut state, OverlayAction::Open);
        }
    }
    for exp in &b.expected {
        if exp == "open=true" && !state.open {
            failures.push(BehaviorFailure {
                name: b.name.clone(),
                message: "期待値: open=true, 実際: false".to_string(),
            });
        }
    }
}

fn behavior_popover(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut popover = Popover;
    let mut state = PopoverState::new();
    for action_str in &b.sequence {
        if action_str == "Open" {
            popover.reduce(&mut state, PopoverAction::Open);
        }
    }
    for exp in &b.expected {
        if exp == "open=true" && !state.open {
            failures.push(BehaviorFailure {
                name: b.name.clone(),
                message: "期待値: open=true, 実際: false".to_string(),
            });
        }
    }
}

fn behavior_tooltip(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut tooltip = Tooltip;
    let mut state = TooltipState::new("Tip");
    for action_str in &b.sequence {
        if action_str == "Open" {
            tooltip.reduce(&mut state, TooltipAction::Open);
        }
    }
    for exp in &b.expected {
        if exp == "open=true" && !state.open {
            failures.push(BehaviorFailure {
                name: b.name.clone(),
                message: "期待値: open=true, 実際: false".to_string(),
            });
        }
    }
}

/// メニューの標準内容: 0 Cut, 1 Copy, 2 区切り, 3 Paste (無効), 4 More (Alpha, Beta), 5 Wrap (checked=false)。
fn menu_fixture() -> MenuState {
    let mut state = MenuState::new();
    state.items = vec![
        MenuItemData::new("Cut"),
        MenuItemData::new("Copy"),
        MenuItemData::divider(),
        MenuItemData::new("Paste").with_disabled(true),
        MenuItemData::submenu(
            "More",
            vec![MenuItemData::new("Alpha"), MenuItemData::new("Beta")],
        ),
        MenuItemData::new("Wrap").with_checked(false),
    ];
    state
}

/// `Name(a,b)` の 2 引数を添字の組にする。
fn level_index(args: &str) -> Option<(usize, usize)> {
    let (level, index) = args.split_once(',')?;
    Some((level.trim().parse().ok()?, index.trim().parse().ok()?))
}

/// 操作: `Select(i)`, `Key(名前)`, `Hover(階層,i)`, `Activate(階層,i)`。
fn menu_action(text: &str) -> Option<MenuAction> {
    let (name, args) = call(text)?;
    match name {
        "Select" => Some(MenuAction::Select(args.trim().parse().ok()?)),
        "Key" => Some(MenuAction::Key(key_named(args)?)),
        "Hover" => level_index(args).map(|(level, index)| MenuAction::Hover { level, index }),
        "Activate" => level_index(args).map(|(level, index)| MenuAction::Activate { level, index }),
        _ => None,
    }
}

fn path_text(path: &[usize]) -> String {
    path.iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(".")
}

/// `menu` の状態の期待値: `selected_index`, `focused`, `open_submenu` (`4`, `4.1`), `activated`, `checked` (項目 5)。
fn menu_expectation(menu: &MenuState, exp: &str) -> Option<bool> {
    let (key, value) = exp.split_once('=')?;
    Some(match key {
        "selected_index" => value == index_text(menu.selected_index),
        "focused" => value == index_text(menu.focused),
        "open_submenu" => value == path_text(&menu.open_submenu),
        "activated" => value == menu.activated().map_or_else(String::new, path_text),
        "checked" => flag_arg(value) == menu.items.get(5).and_then(|item| item.checked),
        _ => return None,
    })
}

fn behavior_menu(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut state = menu_fixture();
    for text in &b.sequence {
        match menu_action(text) {
            Some(action) => {
                let _ = Menu.reduce(&mut state, action);
            }
            None => failures.push(BehaviorFailure {
                name: b.name.clone(),
                message: format!("解釈できない操作: {text}"),
            }),
        }
    }
    for exp in &b.expected {
        if menu_expectation(&state, exp) != Some(true) {
            failures.push(BehaviorFailure {
                name: b.name.clone(),
                message: format!("期待値: {exp}, 実際: {state:?}"),
            });
        }
    }
}

/// 操作: `Open(x,y)`, `Close`, 他は `menu_action`。期待値: `open`, `at=x,y`, `menu_action` の期待値。
fn behavior_context_menu(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut state = ContextMenuState::new();
    state.menu = menu_fixture();
    for text in &b.sequence {
        let action = match call(text) {
            Some(("Open", args)) => args
                .split_once(',')
                .and_then(|(x, y)| Some([x.trim().parse().ok()?, y.trim().parse().ok()?]))
                .map(|at| ContextMenuAction::Open { at }),
            Some(("Close", _)) => Some(ContextMenuAction::Close),
            _ => menu_action(text).map(ContextMenuAction::Menu),
        };
        match action {
            Some(action) => {
                let _ = ContextMenu.reduce(&mut state, action);
            }
            None => failures.push(BehaviorFailure {
                name: b.name.clone(),
                message: format!("解釈できない操作: {text}"),
            }),
        }
    }
    for exp in &b.expected {
        let ok = match exp.split_once('=') {
            Some(("open", value)) => Some(flag_arg(value) == Some(state.open)),
            Some(("at", value)) => Some(value == format!("{},{}", state.at[0], state.at[1])),
            _ => menu_expectation(&state.menu, exp),
        };
        if ok != Some(true) {
            failures.push(BehaviorFailure {
                name: b.name.clone(),
                message: format!("期待値: {exp}, 実際: {state:?}"),
            });
        }
    }
}

/// 操作: `Click`, 他は `menu_action`。期待値: `open`, `menu_action` の期待値。
fn behavior_action_menu(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut state = ActionMenuState::new();
    state.menu = menu_fixture();
    for text in &b.sequence {
        let action = if text == "Click" {
            Some(ActionMenuAction::Button(ActionButtonAction::Click))
        } else if let Some(("Key", args)) = call(text) {
            key_named(args).map(ActionMenuAction::Key)
        } else {
            menu_action(text).map(ActionMenuAction::Menu)
        };
        match action {
            Some(action) => {
                let _ = ActionMenu.reduce(&mut state, action);
            }
            None => failures.push(BehaviorFailure {
                name: b.name.clone(),
                message: format!("解釈できない操作: {text}"),
            }),
        }
    }
    for exp in &b.expected {
        let ok = match exp.split_once('=') {
            Some(("open", value)) => Some(flag_arg(value) == Some(state.popover.open)),
            _ => menu_expectation(&state.menu, exp),
        };
        if ok != Some(true) {
            failures.push(BehaviorFailure {
                name: b.name.clone(),
                message: format!("期待値: {exp}, 実際: {state:?}"),
            });
        }
    }
}

/// メニューバーの標準内容: File と Edit。どちらも `menu_fixture`。
/// 操作: `Open(i)`, `Hover(i)`, `Close`, `Key(名前)`, `Activate(階層,i)`。
/// 期待値: `open=i` (空は閉), `bar_focused=i`, 開いているメニューについて `menu_action` の期待値。
fn behavior_menu_bar(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut state = MenuBarState::new()
        .with_menu("File", menu_fixture())
        .with_menu("Edit", menu_fixture());
    for text in &b.sequence {
        let action = match call(text) {
            Some(("Open", args)) => args.trim().parse().ok().map(MenuBarAction::Open),
            Some(("Hover", args)) => args.trim().parse().ok().map(MenuBarAction::Hover),
            Some(("Close", _)) => Some(MenuBarAction::Close),
            Some(("Key", args)) => key_named(args).map(MenuBarAction::Key),
            _ => menu_action(text).map(MenuBarAction::Menu),
        };
        match action {
            Some(action) => {
                let _ = MenuBar.reduce(&mut state, action);
            }
            None => failures.push(BehaviorFailure {
                name: b.name.clone(),
                message: format!("解釈できない操作: {text}"),
            }),
        }
    }
    let shown = state
        .open
        .or(state.focused)
        .and_then(|i| state.menus.get(i));
    for exp in &b.expected {
        let ok = match exp.split_once('=') {
            Some(("open", value)) => Some(value == index_text(state.open)),
            Some(("bar_focused", value)) => Some(value == index_text(state.focused)),
            _ => shown.and_then(|(_, menu)| menu_expectation(menu, exp)),
        };
        if ok != Some(true) {
            failures.push(BehaviorFailure {
                name: b.name.clone(),
                message: format!("期待値: {exp}, 実際: {state:?}"),
            });
        }
    }
}

fn behavior_picker(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut picker = Picker;
    let mut state = PickerState::new();
    for action_str in &b.sequence {
        if action_str == "Select(Option1)" {
            picker.reduce(&mut state, PickerAction::Select("Option1".to_string()));
        }
    }
    for exp in &b.expected {
        if exp == "selected=Option1" && state.value.as_deref() != Some("Option1") {
            failures.push(BehaviorFailure {
                name: b.name.clone(),
                message: format!("期待値: selected=Option1, 実際: {:?}", state.value),
            });
        }
    }
}

fn behavior_combobox(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut combobox = Combobox;
    let mut state = ComboboxState::new();
    for action_str in &b.sequence {
        if action_str == "SetValue(Apple)" {
            combobox.reduce(&mut state, ComboboxAction::SetValue("Apple".to_string()));
        }
    }
    for exp in &b.expected {
        if exp == "value=Apple" && state.value() != "Apple" {
            failures.push(BehaviorFailure {
                name: b.name.clone(),
                message: format!("期待値: value=Apple, 実際: {}", state.value()),
            });
        }
    }
}

fn behavior_dialog(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut dialog = Dialog;
    let mut state = DialogState::new("Title");
    state.open = true;
    for action_str in &b.sequence {
        if action_str == "Dismiss" {
            dialog.reduce(&mut state, DialogAction::Dismiss);
        }
    }
    for exp in &b.expected {
        if exp == "open=false" && state.open {
            failures.push(BehaviorFailure {
                name: b.name.clone(),
                message: "期待値: open=false, 実際: true".to_string(),
            });
        }
    }
}

fn behavior_toast(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut toast = Toast;
    let mut state = ToastState::new("Message");
    state.open = true;
    for action_str in &b.sequence {
        if action_str == "Close" {
            toast.reduce(&mut state, ToastAction::Close);
        }
    }
    for exp in &b.expected {
        if exp == "open=false" && state.open {
            failures.push(BehaviorFailure {
                name: b.name.clone(),
                message: "期待値: open=false, 実際: true".to_string(),
            });
        }
    }
}

fn behavior_tray(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut tray = Tray;
    let mut state = TrayState::new();
    state.open = true;
    for action_str in &b.sequence {
        if action_str == "Close" {
            tray.reduce(&mut state, TrayAction::Close);
        }
    }
    for exp in &b.expected {
        if exp == "open=false" && state.open {
            failures.push(BehaviorFailure {
                name: b.name.clone(),
                message: "期待値: open=false, 実際: true".to_string(),
            });
        }
    }
}

fn behavior_accordion(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut accordion = Accordion;
    let mut state = AccordionState::new();
    for action_str in &b.sequence {
        if action_str == "Toggle(0)" {
            accordion.reduce(&mut state, AccordionAction::Toggle(0));
        }
    }
    for exp in &b.expected {
        if exp == "open_index=0" && state.open_indexes != vec![0] {
            failures.push(BehaviorFailure {
                name: b.name.clone(),
                message: format!("期待値: open_index=0, 実際: {:?}", state.open_indexes),
            });
        }
    }
}

fn behavior_avatar(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut avatar = Avatar;
    let mut state = AvatarState::new();
    for action_str in &b.sequence {
        if action_str == "SetDisabled(true)" {
            avatar.reduce(&mut state, AvatarAction::SetDisabled(true));
        }
    }
    for exp in &b.expected {
        if exp == "disabled=true" && !state.is_disabled {
            failures.push(BehaviorFailure {
                name: b.name.clone(),
                message: "期待値: disabled=true, 実際: false".to_string(),
            });
        }
    }
}

fn behavior_breadcrumbs(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut bc = Breadcrumbs;
    let mut state = BreadcrumbsState::new();
    for action_str in &b.sequence {
        if action_str == "Select(1)" {
            bc.reduce(&mut state, BreadcrumbsAction::Select(1));
        }
    }
    for exp in &b.expected {
        if exp == "selected_index=1" && state.selected_index != Some(1) {
            failures.push(BehaviorFailure {
                name: b.name.clone(),
                message: format!("期待値: selected_index=1, 実際: {:?}", state.selected_index),
            });
        }
    }
}

fn behavior_card(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut card = Card;
    let mut state = CardState::new("Test");
    for action_str in &b.sequence {
        if action_str == "ToggleSelected" {
            card.reduce(&mut state, CardAction::ToggleSelected);
        }
    }
    for exp in &b.expected {
        if exp == "selected=true" && !state.selected {
            failures.push(BehaviorFailure {
                name: b.name.clone(),
                message: "期待値: selected=true, 実際: false".to_string(),
            });
        }
    }
}

fn behavior_sidenav(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut sn = Sidenav;
    let mut state = SidenavState::new();
    for action_str in &b.sequence {
        if action_str == "Select(1)" {
            sn.reduce(&mut state, SidenavAction::Select(1));
        }
    }
    for exp in &b.expected {
        if exp == "selected_index=1" && state.selected_index != Some(1) {
            failures.push(BehaviorFailure {
                name: b.name.clone(),
                message: format!("期待値: selected_index=1, 実際: {:?}", state.selected_index),
            });
        }
    }
}

fn behavior_split_view(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut sv = SplitView;
    let mut state = SplitViewState::new();
    for action_str in &b.sequence {
        if action_str == "SetPosition(0.5)" {
            sv.reduce(&mut state, SplitViewAction::SetPosition(0.5));
        }
    }
    for exp in &b.expected {
        if exp == "position=0.5" && (state.position - 0.5).abs() > 0.001 {
            failures.push(BehaviorFailure {
                name: b.name.clone(),
                message: format!("期待値: position=0.5, 実際: {}", state.position),
            });
        }
    }
}

/// 初期値なし (5 行)。操作: `SelectRow(i)`, `DeselectRow(i)`, `Click(i)`, `ShiftClick(i)`, `SelectAll`, `ClearSelection`。
/// 期待値: `selected_rows=[i,j]`。
fn table_action(text: &str) -> Option<TableAction> {
    let (name, args) = call(text)?;
    let row = || args.trim().parse::<usize>().ok();
    let click = |shift| {
        Some(TableAction::Click {
            row: row()?,
            modifiers: Modifiers {
                shift,
                ..Modifiers::default()
            },
        })
    };
    match name {
        "SelectRow" => row().map(TableAction::SelectRow),
        "DeselectRow" => row().map(TableAction::DeselectRow),
        "Click" => click(false),
        "ShiftClick" => click(true),
        "SelectAll" => Some(TableAction::SelectAll),
        "ClearSelection" => Some(TableAction::ClearSelection),
        _ => None,
    }
}

fn joined<T: ToString>(values: impl IntoIterator<Item = T>) -> String {
    values
        .into_iter()
        .map(|value| value.to_string())
        .collect::<Vec<_>>()
        .join(",")
}

fn behavior_table(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut fail = |message: String| {
        failures.push(BehaviorFailure {
            name: b.name.clone(),
            message,
        });
    };
    let mut state = TableState::new(5);
    for text in &b.sequence {
        match table_action(text) {
            Some(action) => {
                let _ = Table.reduce(&mut state, action);
            }
            None => fail(format!("解釈できない操作: {text}")),
        }
    }
    let actual = format!(
        "selected_rows=[{}]",
        joined(state.selection.selected().iter())
    );
    for exp in &b.expected {
        if *exp != actual {
            fail(format!("期待値: {exp}, 実際: {actual}"));
        }
    }
}

fn focus_move(text: &str) -> Option<FocusMove> {
    match text.trim() {
        "Up" => Some(FocusMove::Up),
        "Down" => Some(FocusMove::Down),
        "Home" => Some(FocusMove::Home),
        "End" => Some(FocusMove::End),
        _ => None,
    }
}

fn click_modifiers(name: &str) -> Option<Modifiers> {
    let base = Modifiers::default();
    match name {
        "Click" => Some(base),
        "ShiftClick" => Some(Modifiers {
            shift: true,
            ..base
        }),
        "CtrlClick" => Some(Modifiers { ctrl: true, ..base }),
        _ => None,
    }
}

fn list_view_action(text: &str) -> Option<ListViewAction> {
    let (name, args) = call(text)?;
    if let Some(modifiers) = click_modifiers(name) {
        return Some(ListViewAction::Click {
            index: args.trim().parse().ok()?,
            modifiers,
        });
    }
    match name {
        "Focus" => focus_move(args).map(ListViewAction::Focus),
        "Activate" => Some(ListViewAction::Activate),
        "SelectAll" => Some(ListViewAction::SelectAll),
        "Clear" => Some(ListViewAction::Clear),
        "SetRowCount" => args.trim().parse().ok().map(ListViewAction::SetRowCount),
        _ => None,
    }
}

/// 初期値: `selects` (`single` / `multiple` / `none`)、`rows` (既定 5)。
/// 操作: `Click(i)`, `ShiftClick(i)`, `CtrlClick(i)`, `Focus(Up|Down|Home|End)`, `Activate`, `SelectAll`, `Clear`, `SetRowCount(n)`。
/// 期待値: `selected=i,j`, `focused=i`, `rows=n`。
fn behavior_list_view(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut fail = |message: String| {
        failures.push(BehaviorFailure {
            name: b.name.clone(),
            message,
        });
    };
    let rows = b
        .initial
        .get("rows")
        .and_then(|value| value.parse().ok())
        .unwrap_or(5);
    let mut state = ListViewState::new(rows, selection_mode(b));
    for text in &b.sequence {
        match list_view_action(text) {
            Some(action) => {
                let _ = ListView.reduce(&mut state, action);
            }
            None => fail(format!("解釈できない操作: {text}")),
        }
    }
    let selected = joined(state.selection.selected().iter());
    let focused = index_text(state.focused);
    let row_count = state.row_count.to_string();
    for exp in &b.expected {
        let ok = match exp.split_once('=') {
            Some(("selected", value)) => value == selected,
            Some(("focused", value)) => value == focused,
            Some(("rows", value)) => value == row_count,
            _ => false,
        };
        if !ok {
            fail(format!(
                "期待値: {exp}, 実際: selected={selected} focused={focused} rows={row_count}"
            ));
        }
    }
}

fn selection_mode(b: &BehaviorTest) -> SelectionMode {
    match b.initial.get("selects").map(String::as_str) {
        Some("multiple") => SelectionMode::Multiple,
        Some("none") => SelectionMode::None,
        _ => SelectionMode::Single,
    }
}

/// 木 1(2(4, 5), 3)。(id, 親 (0 は根), 子を持つか)。
const TREE: [(u64, u64, bool); 5] = [
    (1, 0, true),
    (2, 1, true),
    (4, 2, false),
    (5, 2, false),
    (3, 1, false),
];

/// `TREE` を `expanded` に従って平坦化する。ホストの責務を模す。
fn flatten_tree(parent: u64, depth: usize, expanded: &BTreeSet<u64>) -> Vec<TreeRowMeta> {
    TREE.iter()
        .filter(|&&(_, owner, _)| owner == parent)
        .flat_map(|&(id, _, expandable)| {
            let row = TreeRowMeta {
                id,
                depth,
                expandable,
            };
            let children = if expanded.contains(&id) {
                flatten_tree(id, depth + 1, expanded)
            } else {
                Vec::new()
            };
            std::iter::once(row).chain(children)
        })
        .collect()
}

fn tree_view_action(text: &str) -> Option<TreeViewAction> {
    let (name, args) = call(text)?;
    let id = || args.trim().parse::<u64>().ok();
    if let Some(modifiers) = click_modifiers(name) {
        return Some(TreeViewAction::Click {
            id: id()?,
            modifiers,
        });
    }
    match name {
        "Toggle" => id().map(TreeViewAction::Toggle),
        "Expand" => id().map(TreeViewAction::Expand),
        "Collapse" => id().map(TreeViewAction::Collapse),
        "Focus" => focus_move(args).map(TreeViewAction::Focus),
        "Left" => Some(TreeViewAction::Left),
        "Right" => Some(TreeViewAction::Right),
        "Activate" => Some(TreeViewAction::Activate),
        _ => None,
    }
}

/// 木 `TREE` を使う。操作: `Toggle(id)`, `Expand(id)`, `Collapse(id)`, `Click(id)`, `Focus(..)`, `Left`, `Right`, `Activate`。
/// 操作ごとに平坦化し直して `SetRows` を送る。期待値: `rows=id,..`, `focused=id`, `expanded=id,..`, `selected=id,..`。
fn behavior_tree_view(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut fail = |message: String| {
        failures.push(BehaviorFailure {
            name: b.name.clone(),
            message,
        });
    };
    let mut state = TreeViewState::new(selection_mode(b));
    let reflow = |state: &mut TreeViewState| {
        let rows = flatten_tree(0, 0, &state.expanded);
        let _ = TreeView.reduce(state, TreeViewAction::SetRows(rows));
    };
    reflow(&mut state);
    for text in &b.sequence {
        match tree_view_action(text) {
            Some(action) => {
                let _ = TreeView.reduce(&mut state, action);
                reflow(&mut state);
            }
            None => fail(format!("解釈できない操作: {text}")),
        }
    }
    let rows = joined(state.rows.iter().map(|row| row.id));
    let focused = state.focused.map_or_else(String::new, |id| id.to_string());
    let expanded = joined(state.expanded.iter());
    let selected = joined(state.selection.selected().iter());
    for exp in &b.expected {
        let ok = match exp.split_once('=') {
            Some(("rows", value)) => value == rows,
            Some(("focused", value)) => value == focused,
            Some(("expanded", value)) => value == expanded,
            Some(("selected", value)) => value == selected,
            _ => false,
        };
        if !ok {
            fail(format!(
                "期待値: {exp}, 実際: rows={rows} focused={focused} expanded={expanded} selected={selected}"
            ));
        }
    }
}

fn behavior_tabs(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut tabs = Tabs;
    let mut state = TabsState::new();
    for action_str in &b.sequence {
        if action_str == "SelectTab(1)" {
            tabs.reduce(&mut state, TabsAction::SelectTab(1));
        }
    }
    for exp in &b.expected {
        if exp == "selected_index=1" && state.selected_index != 1 {
            failures.push(BehaviorFailure {
                name: b.name.clone(),
                message: format!("期待値: selected_index=1, 実際: {}", state.selected_index),
            });
        }
    }
}

fn behavior_top_nav(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut tn = TopNav;
    let mut state = TopNavState::new();
    for action_str in &b.sequence {
        if action_str == "Select(1)" {
            tn.reduce(&mut state, TopNavAction::Select(1));
        }
    }
    for exp in &b.expected {
        if exp == "selected_index=1" && state.selected_index != Some(1) {
            failures.push(BehaviorFailure {
                name: b.name.clone(),
                message: format!("期待値: selected_index=1, 実際: {:?}", state.selected_index),
            });
        }
    }
}

fn behavior_color_area(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut area = ColorArea;
    let mut state = ColorAreaState::new();
    for action_str in &b.sequence {
        if action_str == "SetCoordinates(0.5, 0.5)" {
            area.reduce(&mut state, ColorAreaAction::SetCoordinates(0.5, 0.5));
        }
    }
    for exp in &b.expected {
        if exp == "x=0.5" && (state.x() - 0.5).abs() > 0.001 {
            failures.push(BehaviorFailure {
                name: b.name.clone(),
                message: format!("期待値: x=0.5, 実際: {}", state.x()),
            });
        }
        if exp == "y=0.5" && (state.y() - 0.5).abs() > 0.001 {
            failures.push(BehaviorFailure {
                name: b.name.clone(),
                message: format!("期待値: y=0.5, 実際: {}", state.y()),
            });
        }
    }
}

fn behavior_color_slider(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut slider = ColorSlider;
    let mut state = ColorSliderState::new();
    for action_str in &b.sequence {
        if action_str == "SetValue(0.75)" {
            slider.reduce(&mut state, ColorSliderAction::SetValue(0.75));
        }
    }
    for exp in &b.expected {
        if exp == "value=0.75" && (state.value() - 0.75).abs() > 0.001 {
            failures.push(BehaviorFailure {
                name: b.name.clone(),
                message: format!("期待値: value=0.75, 実際: {}", state.value()),
            });
        }
    }
}

fn behavior_color_wheel(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut wheel = ColorWheel;
    let mut state = ColorWheelState::new();
    for action_str in &b.sequence {
        if action_str == "SetHue(180.0)" {
            wheel.reduce(&mut state, ColorWheelAction::SetHue(180.0));
        }
    }
    for exp in &b.expected {
        if exp == "hue=180.0" && (state.hue() - 180.0).abs() > 0.001 {
            failures.push(BehaviorFailure {
                name: b.name.clone(),
                message: format!("期待値: hue=180.0, 実際: {}", state.hue()),
            });
        }
    }
}

fn behavior_color_field(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut field = ColorField;
    let mut state = ColorFieldState::new();
    for action_str in &b.sequence {
        if action_str == "SetColor(#ff0000)" {
            field.reduce(
                &mut state,
                ColorFieldAction::SetColor("#ff0000".to_string()),
            );
        }
    }
    for exp in &b.expected {
        if exp == "value=#ff0000" && state.value() != "#ff0000" {
            failures.push(BehaviorFailure {
                name: b.name.clone(),
                message: format!("期待値: value=#ff0000, 実際: {}", state.value()),
            });
        }
    }
}

fn behavior_swatch(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut swatch = Swatch;
    let mut state = SwatchState::new([1.0, 0.0, 0.0, 1.0]);
    for action_str in &b.sequence {
        if action_str == "ToggleSelected" {
            swatch.reduce(&mut state, SwatchAction::ToggleSelected);
        }
    }
    for exp in &b.expected {
        if exp == "selected=true" && !state.is_selected {
            failures.push(BehaviorFailure {
                name: b.name.clone(),
                message: "期待値: selected=true, 実際: false".to_string(),
            });
        }
    }
}

fn behavior_swatch_group(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut group = SwatchGroup;
    let mut state = SwatchGroupState::new();
    for action_str in &b.sequence {
        if action_str == "Select(#00ff00)" {
            group.reduce(&mut state, SwatchGroupAction::Select("#00ff00".to_string()));
        }
    }
    for exp in &b.expected {
        if exp == "selected=#00ff00" && state.selected.as_deref() != Some("#00ff00") {
            failures.push(BehaviorFailure {
                name: b.name.clone(),
                message: format!("期待値: selected=#00ff00, 実際: {:?}", state.selected),
            });
        }
    }
}

/// `"a,b"` を 2 つの数にする。
fn pair(text: &str) -> Option<[f32; 2]> {
    let (a, b) = text.split_once(',')?;
    Some([a.trim().parse().ok()?, b.trim().parse().ok()?])
}

fn scroll_axis(text: &str) -> Option<ScrollAxis> {
    match text.trim() {
        "horizontal" => Some(ScrollAxis::Horizontal),
        "vertical" => Some(ScrollAxis::Vertical),
        _ => None,
    }
}

fn scroll_dir(text: &str) -> Option<ScrollDir> {
    match text.trim() {
        "backward" => Some(ScrollDir::Backward),
        "forward" => Some(ScrollDir::Forward),
        _ => None,
    }
}

/// `Name(args)` または `Name` を `ScrollViewAction` にする。書式は `cases/scroll-view.toml` の例を参照。
fn scroll_action(text: &str) -> Option<ScrollViewAction> {
    let (name, args) = match text.split_once('(') {
        Some((name, rest)) => (name, rest.strip_suffix(')')?),
        None => (text, ""),
    };
    let (head, tail) = args.split_once(',').unwrap_or((args, ""));
    match name {
        "Wheel" => {
            let [dx, dy] = pair(args)?;
            Some(ScrollViewAction::Wheel { dx, dy })
        }
        "ScrollTo" => Some(ScrollViewAction::ScrollTo(pair(args)?)),
        "ScrollIntoView" => {
            let (low, high) = args.split_once(';')?;
            let [x0, y0] = pair(low)?;
            let [x1, y1] = pair(high)?;
            Some(ScrollViewAction::ScrollIntoView {
                rect: [x0, y0, x1, y1],
            })
        }
        "Step" => Some(ScrollViewAction::Step {
            axis: scroll_axis(head)?,
            dir: scroll_dir(tail)?,
        }),
        "Page" => Some(ScrollViewAction::Page {
            axis: scroll_axis(head)?,
            dir: scroll_dir(tail)?,
        }),
        "ThumbPress" => Some(ScrollViewAction::ThumbPress {
            axis: scroll_axis(head)?,
            grab: tail.trim().parse().ok()?,
        }),
        "ThumbDrag" => Some(ScrollViewAction::ThumbDrag {
            axis: scroll_axis(head)?,
            pos: tail.trim().parse().ok()?,
        }),
        "ThumbRelease" => Some(ScrollViewAction::ThumbRelease),
        "Hover" => Some(ScrollViewAction::Hover(args.trim().parse().ok()?)),
        _ => None,
    }
}

/// 初期値: `axes` (vertical | horizontal | both)、`viewport` と `content` (`"w,h"`)。
/// 操作列: `Wheel(dx,dy)`, `ScrollTo(x,y)`, `ScrollIntoView(x0,y0;x1,y1)`, `Step(axis,dir)`, `Page(axis,dir)`,
/// `ThumbPress(axis,grab)`, `ThumbDrag(axis,pos)`, `ThumbRelease`, `Hover(bool)`。
/// 期待値: `offset=x,y`, `dragging=bool`。
fn behavior_scroll_view(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut fail = |message: String| {
        failures.push(BehaviorFailure {
            name: b.name.clone(),
            message,
        });
    };
    let axes = match b.initial.get("axes").map(String::as_str) {
        Some("horizontal") => ScrollAxes::Horizontal,
        Some("both") => ScrollAxes::Both,
        _ => ScrollAxes::Vertical,
    };
    let mut state = ScrollViewState::new(axes);
    let mut view = ScrollView;
    let measured = ScrollViewAction::Measured {
        viewport: b
            .initial
            .get("viewport")
            .and_then(|v| pair(v))
            .unwrap_or([0.0; 2]),
        content: b
            .initial
            .get("content")
            .and_then(|v| pair(v))
            .unwrap_or([0.0; 2]),
    };
    let _ = view.reduce(&mut state, measured);
    for text in &b.sequence {
        match scroll_action(text) {
            Some(action) => {
                let _ = view.reduce(&mut state, action);
            }
            None => fail(format!("解釈できない操作: {text}")),
        }
    }
    for exp in &b.expected {
        let ok = match exp.split_once('=') {
            Some(("offset", value)) => pair(value).is_some_and(|[x, y]| {
                (state.offset[0] - x).abs() < 1e-3 && (state.offset[1] - y).abs() < 1e-3
            }),
            Some(("dragging", value)) => value.trim().parse().ok() == Some(state.is_dragging()),
            _ => false,
        };
        if !ok {
            fail(format!(
                "期待値: {exp}, 実際: offset={:?} dragging={}",
                state.offset,
                state.is_dragging()
            ));
        }
    }
}

/// `Name(args)` または `Name` を名前と引数に分ける。
fn call(text: &str) -> Option<(&str, &str)> {
    match text.split_once('(') {
        Some((name, rest)) => Some((name, rest.strip_suffix(')')?)),
        None => Some((text, "")),
    }
}

/// `"0,2"` を添字の列にする。空文字列は空。
fn indexes(text: &str) -> Vec<usize> {
    text.split(',')
        .filter_map(|part| part.trim().parse().ok())
        .collect()
}

fn index_text(index: Option<usize>) -> String {
    index.map_or_else(String::new, |value| value.to_string())
}

fn initial_flag(b: &BehaviorTest, key: &str) -> bool {
    b.initial.get(key).is_some_and(|value| value == "true")
}

fn item_count(b: &BehaviorTest) -> usize {
    b.initial
        .get("items")
        .and_then(|value| value.parse().ok())
        .unwrap_or(0)
}

fn disabled_items(b: &BehaviorTest) -> Vec<usize> {
    b.initial
        .get("disabled_items")
        .map_or_else(Vec::new, |value| indexes(value))
}

/// `"1,Action"` を添字と残りにする。
fn item_args(args: &str) -> Option<(usize, &str)> {
    let (index, rest) = args.split_once(',')?;
    Some((index.trim().parse().ok()?, rest.trim()))
}

fn flag_arg(args: &str) -> Option<bool> {
    args.trim().parse().ok()
}

fn action_button_action(text: &str) -> Option<ActionButtonAction> {
    let (name, args) = call(text)?;
    match name {
        "SetHovered" => Some(ActionButtonAction::SetHovered(flag_arg(args)?)),
        "SetFocused" => Some(ActionButtonAction::SetFocused(flag_arg(args)?)),
        "SetActive" => Some(ActionButtonAction::SetActive(flag_arg(args)?)),
        _ => None,
    }
}

fn button_action(text: &str) -> Option<ButtonAction> {
    let (name, args) = call(text)?;
    match name {
        "SetHovered" => Some(ButtonAction::SetHovered(flag_arg(args)?)),
        "SetFocused" => Some(ButtonAction::SetFocused(flag_arg(args)?)),
        "SetActive" => Some(ButtonAction::SetActive(flag_arg(args)?)),
        "Click" => Some(ButtonAction::Click),
        _ => None,
    }
}

fn close_button_action(text: &str) -> Option<CloseButtonAction> {
    let (name, args) = call(text)?;
    match name {
        "SetHovered" => Some(CloseButtonAction::SetHovered(flag_arg(args)?)),
        "SetFocused" => Some(CloseButtonAction::SetFocused(flag_arg(args)?)),
        "SetActive" => Some(CloseButtonAction::SetActive(flag_arg(args)?)),
        "Click" => Some(CloseButtonAction::Click),
        _ => None,
    }
}

fn key_named(text: &str) -> Option<Key> {
    match text.trim() {
        "ArrowLeft" => Some(Key::ArrowLeft),
        "ArrowRight" => Some(Key::ArrowRight),
        "ArrowUp" => Some(Key::ArrowUp),
        "ArrowDown" => Some(Key::ArrowDown),
        "Home" => Some(Key::Home),
        "End" => Some(Key::End),
        "Enter" => Some(Key::Enter),
        "Space" => Some(Key::Character(' ')),
        "Escape" => Some(Key::Escape),
        other => {
            let mut chars = other.chars();
            match (chars.next(), chars.next()) {
                (Some(c), None) => Some(Key::Character(c)),
                _ => None,
            }
        }
    }
}

fn action_group_action(text: &str) -> Option<ActionGroupAction> {
    let (name, args) = call(text)?;
    match name {
        "Select" => {
            let (index, mods) = args.split_once(',').unwrap_or((args, ""));
            Some(ActionGroupAction::Select {
                index: index.trim().parse().ok()?,
                modifiers: Modifiers {
                    shift: mods.contains("shift"),
                    ctrl: mods.contains("ctrl"),
                    ..Modifiers::default()
                },
            })
        }
        "SelectAll" => Some(ActionGroupAction::SelectAll),
        "Clear" => Some(ActionGroupAction::Clear),
        "Key" => Some(ActionGroupAction::Key(key_named(args)?)),
        "Item" => {
            let (index, rest) = item_args(args)?;
            Some(ActionGroupAction::Item {
                index,
                action: action_button_action(rest)?,
            })
        }
        _ => None,
    }
}

/// 初期値: `items` (個数), `disabled_items` (`"0,3"`), `selects` (none | single | multiple), `vertical`, `disabled`。
/// 操作列: `Select(i[,shift|ctrl])`, `SelectAll`, `Clear`, `Key(名前)`, `Item(i,SetHovered(bool))`。
/// 期待値: `selected=0,2`, `focused=i`, `hovered=i` (空は該当なし)。
fn behavior_action_group(component: &str, b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut fail = |message: String| {
        failures.push(BehaviorFailure {
            name: b.name.clone(),
            message,
        });
    };
    let mut state = match component {
        "ToggleButtonGroup" => ActionGroupState::toggle_button_group(),
        "ActionButtonGroup" => ActionGroupState::action_button_group(),
        _ => ActionGroupState::new(SelectionMode::None),
    };
    match b.initial.get("selects").map(String::as_str) {
        Some("single") => state.selection.set_mode(SelectionMode::Single),
        Some("multiple") => state.selection.set_mode(SelectionMode::Multiple),
        Some("none") => state.selection.set_mode(SelectionMode::None),
        _ => {}
    }
    let disabled = disabled_items(b);
    state.items = (0..item_count(b))
        .map(|index| {
            let mut item = ActionButtonState::new().with_label(format!("Item {index}"));
            item.options.is_disabled = disabled.contains(&index);
            item
        })
        .collect();
    state = state
        .with_vertical(initial_flag(b, "vertical"))
        .with_disabled(initial_flag(b, "disabled"));
    let mut group = ActionGroup;
    for text in &b.sequence {
        match action_group_action(text) {
            Some(action) => {
                let _ = group.reduce(&mut state, action);
            }
            None => fail(format!("解釈できない操作: {text}")),
        }
    }
    let selected = state
        .selection
        .selected()
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(",");
    let focused = index_text(state.focused_index);
    let hovered = index_text(state.items.iter().position(|item| item.hovered));
    for exp in &b.expected {
        let ok = match exp.split_once('=') {
            Some(("selected", value)) => value == selected,
            Some(("focused", value)) => value == focused,
            Some(("hovered", value)) => value == hovered,
            _ => false,
        };
        if !ok {
            fail(format!(
                "期待値: {exp}, 実際: selected={selected} focused={focused} hovered={hovered}"
            ));
        }
    }
}

/// 初期値: `items`, `disabled_items`。操作列: `Item(i,SetHovered(bool))` 等。期待値: `hovered=i`, `active=i`。
fn behavior_button_group(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut fail = |message: String| {
        failures.push(BehaviorFailure {
            name: b.name.clone(),
            message,
        });
    };
    let disabled = disabled_items(b);
    let mut state = ButtonGroupState::new();
    state.items = (0..item_count(b))
        .map(|index| {
            let mut item = ButtonState::new(format!("Item {index}"));
            item.options.is_disabled = disabled.contains(&index);
            item
        })
        .collect();
    let mut group = ButtonGroup;
    for text in &b.sequence {
        let parsed = call(text)
            .filter(|(name, _)| *name == "Item")
            .and_then(|(_, args)| item_args(args))
            .and_then(|(index, rest)| Some((index, button_action(rest)?)));
        match parsed {
            Some((index, action)) => {
                let _ = group.reduce(&mut state, ButtonGroupAction::Item { index, action });
            }
            None => fail(format!("解釈できない操作: {text}")),
        }
    }
    let hovered = index_text(state.items.iter().position(|item| item.hovered));
    let active = index_text(state.items.iter().position(|item| item.active));
    for exp in &b.expected {
        let ok = match exp.split_once('=') {
            Some(("hovered", value)) => value == hovered,
            Some(("active", value)) => value == active,
            _ => false,
        };
        if !ok {
            fail(format!(
                "期待値: {exp}, 実際: hovered={hovered} active={active}"
            ));
        }
    }
}

/// 初期値: `disabled`。操作列: `SetHovered(bool)`, `SetFocused(bool)`, `SetActive(bool)`, `Click`。
/// 期待値: `hovered=bool`, `focused=bool`, `active=bool`。
fn behavior_close_button(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut fail = |message: String| {
        failures.push(BehaviorFailure {
            name: b.name.clone(),
            message,
        });
    };
    let mut state = CloseButtonState::new();
    state.options.is_disabled = initial_flag(b, "disabled");
    let mut button = CloseButton;
    for text in &b.sequence {
        match close_button_action(text) {
            Some(action) => {
                let _ = button.reduce(&mut state, action);
            }
            None => fail(format!("解釈できない操作: {text}")),
        }
    }
    for exp in &b.expected {
        let ok = match exp.split_once('=') {
            Some(("hovered", value)) => flag_arg(value) == Some(state.hovered),
            Some(("focused", value)) => flag_arg(value) == Some(state.focused),
            Some(("active", value)) => flag_arg(value) == Some(state.active),
            _ => false,
        };
        if !ok {
            fail(format!("期待値: {exp}, 実際: {state:?}"));
        }
    }
}

/// 初期値: `open`, `close_disabled`。操作列: `Open`, `Close`, `SetCount(n)`, `CloseButton(動作)`。
/// 期待値: `open=bool`, `count=n`, `counter=文字`, `close_hovered=bool`。
fn behavior_action_bar(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut fail = |message: String| {
        failures.push(BehaviorFailure {
            name: b.name.clone(),
            message,
        });
    };
    let mut state = ActionBarState::new();
    state.open = initial_flag(b, "open");
    state.close_button.is_disabled = initial_flag(b, "close_disabled");
    let mut bar = ActionBar;
    for text in &b.sequence {
        let action = call(text).and_then(|(name, args)| match name {
            "Open" => Some(ActionBarAction::Open),
            "Close" => Some(ActionBarAction::Close),
            "SetCount" => Some(ActionBarAction::SetCount(args.trim().parse().ok()?)),
            "CloseButton" => Some(ActionBarAction::CloseButton(close_button_action(args)?)),
            _ => None,
        });
        match action {
            Some(action) => {
                let _ = bar.reduce(&mut state, action);
            }
            None => fail(format!("解釈できない操作: {text}")),
        }
    }
    for exp in &b.expected {
        let ok = match exp.split_once('=') {
            Some(("open", value)) => flag_arg(value) == Some(state.open),
            Some(("count", value)) => value.trim().parse().ok() == Some(state.count),
            Some(("counter", value)) => value == state.counter_text(),
            Some(("close_hovered", value)) => flag_arg(value) == Some(state.close_button.hovered),
            _ => false,
        };
        if !ok {
            fail(format!("期待値: {exp}, 実際: {state:?}"));
        }
    }
}

fn range_handle(text: &str) -> Option<RangeHandle> {
    match text.trim() {
        "Start" => Some(RangeHandle::Start),
        "End" => Some(RangeHandle::End),
        _ => None,
    }
}

fn range_slider_action(text: &str) -> Option<RangeSliderAction> {
    let (name, args) = call(text)?;
    match name {
        "SetStart" => Some(RangeSliderAction::SetStart(args.trim().parse().ok()?)),
        "SetEnd" => Some(RangeSliderAction::SetEnd(args.trim().parse().ok()?)),
        "StepUp" => Some(RangeSliderAction::StepUp(range_handle(args)?)),
        "StepDown" => Some(RangeSliderAction::StepDown(range_handle(args)?)),
        "Press" => Some(RangeSliderAction::Press(range_handle(args)?)),
        "Release" => Some(RangeSliderAction::Release),
        _ => None,
    }
}

/// 初期値の数値。未指定または解釈できなければ `default`。
fn initial_number(b: &BehaviorTest, key: &str, default: f64) -> f64 {
    b.initial
        .get(key)
        .and_then(|value| value.parse().ok())
        .unwrap_or(default)
}

/// 初期値: `min`, `max`, `step`, `min_distance`, `start`, `end`, `disabled`。
/// 操作列: `SetStart(n)`, `SetEnd(n)`, `StepUp(つまみ)`, `StepDown(つまみ)`, `Press(つまみ)`, `Release`。
/// 期待値: `start=n`, `end=n`, `active=Start|End|` (空は押下なし)。
fn behavior_range_slider(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut fail = |message: String| {
        failures.push(BehaviorFailure {
            name: b.name.clone(),
            message,
        });
    };
    let min = initial_number(b, "min", 0.0);
    let max = initial_number(b, "max", 100.0);
    let mut state = RangeSliderState::new("Test", min, max)
        .with_disabled(initial_flag(b, "disabled"))
        .with_step(initial_number(b, "step", 1.0))
        .with_min_distance(initial_number(b, "min_distance", 0.0))
        .with_values(
            initial_number(b, "start", min),
            initial_number(b, "end", max),
        );
    let mut slider = RangeSlider;
    for text in &b.sequence {
        match range_slider_action(text) {
            Some(action) => {
                let _ = slider.reduce(&mut state, action);
            }
            None => fail(format!("解釈できない操作: {text}")),
        }
    }
    let active = state
        .active
        .map_or_else(String::new, |handle| format!("{handle:?}"));
    let equals = |value: &str, actual: f64| {
        value
            .trim()
            .parse::<f64>()
            .is_ok_and(|expected| (expected - actual).abs() < 1e-9)
    };
    for exp in &b.expected {
        let ok = match exp.split_once('=') {
            Some(("start", value)) => equals(value, state.start()),
            Some(("end", value)) => equals(value, state.end()),
            Some(("active", value)) => value == active,
            _ => false,
        };
        if !ok {
            fail(format!(
                "期待値: {exp}, 実際: start={} end={} active={active}",
                state.start(),
                state.end()
            ));
        }
    }
}

fn meter_variant(text: &str) -> Option<MeterVariant> {
    match text.trim() {
        "Informative" => Some(MeterVariant::Informative),
        "Positive" => Some(MeterVariant::Positive),
        "Notice" => Some(MeterVariant::Notice),
        "Negative" => Some(MeterVariant::Negative),
        _ => None,
    }
}

fn meter_action(text: &str) -> Option<MeterAction> {
    let (name, args) = call(text)?;
    match name {
        "SetProgress" => Some(MeterAction::SetProgress(args.trim().parse().ok()?)),
        "SetVariant" => Some(MeterAction::SetVariant(meter_variant(args)?)),
        _ => None,
    }
}

/// 操作列: `SetProgress(n)`, `SetVariant(変種名)`。期待値: `progress=n`, `variant=変種名`。
fn behavior_meter(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut fail = |message: String| {
        failures.push(BehaviorFailure {
            name: b.name.clone(),
            message,
        });
    };
    let mut state = MeterState::new();
    let mut meter = Meter;
    for text in &b.sequence {
        match meter_action(text) {
            Some(action) => {
                let _ = meter.reduce(&mut state, action);
            }
            None => fail(format!("解釈できない操作: {text}")),
        }
    }
    for exp in &b.expected {
        let ok = match exp.split_once('=') {
            Some(("progress", value)) => value
                .trim()
                .parse::<f32>()
                .is_ok_and(|expected| (expected - state.progress()).abs() < 1e-4),
            Some(("variant", value)) => value.trim() == format!("{:?}", state.variant),
            _ => false,
        };
        if !ok {
            fail(format!(
                "期待値: {exp}, 実際: progress={} variant={:?}",
                state.progress(),
                state.variant
            ));
        }
    }
}

/// `"-20,-10"` を値の列にする。空文字列は空。解釈できない要素があれば `None`。
fn float_list(text: &str) -> Option<Vec<f32>> {
    text.split(',')
        .filter(|part| !part.trim().is_empty())
        .map(|part| part.trim().parse().ok())
        .collect()
}

/// `Update(levels;elapsed_ms)`。`levels` は `,` 区切りの dB。
fn level_meter_action(text: &str) -> Option<LevelMeterAction> {
    let (name, args) = call(text)?;
    if name != "Update" {
        return None;
    }
    let (levels, elapsed_ms) = args.split_once(';')?;
    Some(LevelMeterAction::Update {
        levels: float_list(levels)?,
        elapsed_ms: elapsed_ms.trim().parse().ok()?,
    })
}

/// 操作列: `Update(dB,dB,...;経過ms)`。期待値: `levels=dB,...`, `peaks=dB,...`。
fn behavior_level_meter(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut fail = |message: String| {
        failures.push(BehaviorFailure {
            name: b.name.clone(),
            message,
        });
    };
    let mut state = LevelMeterState::new("Test");
    let mut meter = LevelMeter;
    for text in &b.sequence {
        match level_meter_action(text) {
            Some(action) => {
                let _ = meter.reduce(&mut state, action);
            }
            None => fail(format!("解釈できない操作: {text}")),
        }
    }
    let (levels, peaks): (Vec<f32>, Vec<f32>) = (state.levels().collect(), state.peaks().collect());
    let equals = |value: &str, actual: &[f32]| {
        float_list(value).is_some_and(|expected| {
            expected.len() == actual.len()
                && expected
                    .iter()
                    .zip(actual)
                    .all(|(want, got)| (want - got).abs() < 1e-4)
        })
    };
    for exp in &b.expected {
        let ok = match exp.split_once('=') {
            Some(("levels", value)) => equals(value, &levels),
            Some(("peaks", value)) => equals(value, &peaks),
            _ => false,
        };
        if !ok {
            fail(format!(
                "期待値: {exp}, 実際: levels={levels:?} peaks={peaks:?}"
            ));
        }
    }
}

fn dropzone_action(text: &str) -> Option<DropzoneAction> {
    let (name, args) = call(text)?;
    match name {
        "DragEnter" => Some(DropzoneAction::DragEnter(args.trim().parse().ok()?)),
        "DragLeave" => Some(DropzoneAction::DragLeave),
        "Drop" => Some(DropzoneAction::Drop(args.trim().parse().ok()?)),
        "SetFocused" => Some(DropzoneAction::SetFocused(flag_arg(args)?)),
        "SetDisabled" => Some(DropzoneAction::SetDisabled(flag_arg(args)?)),
        _ => None,
    }
}

/// 操作列: `DragEnter(種類)`, `DragLeave`, `Drop(種類)`, `SetFocused(真偽)`, `SetDisabled(真偽)`。
/// 期待値: `drag_over=真偽`, `disabled=真偽`, `focused=真偽`。種類 0 は OS のファイル。
fn behavior_dropzone(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut fail = |message: String| {
        failures.push(BehaviorFailure {
            name: b.name.clone(),
            message,
        });
    };
    let mut state = DropzoneState::new("Test");
    let mut dropzone = Dropzone;
    for text in &b.sequence {
        match dropzone_action(text) {
            Some(action) => {
                let _ = dropzone.reduce(&mut state, action);
            }
            None => fail(format!("解釈できない操作: {text}")),
        }
    }
    for exp in &b.expected {
        let actual = match exp.split_once('=') {
            Some(("drag_over", _)) => Some(state.drag_over()),
            Some(("disabled", _)) => Some(state.is_disabled()),
            Some(("focused", _)) => Some(state.focused),
            _ => None,
        };
        let expected = exp
            .split_once('=')
            .and_then(|(_, value)| value.trim().parse::<bool>().ok());
        if actual.is_none() || actual != expected {
            fail(format!(
                "期待値: {exp}, 実際: drag_over={} disabled={} focused={}",
                state.drag_over(),
                state.is_disabled(),
                state.focused
            ));
        }
    }
}

/// 操作列 `b.sequence` を `parse` で操作へ直し、順に Reducer へ適用する。解釈できない操作は失敗にする。
fn apply_all<R: Reducer>(
    b: &BehaviorTest,
    failures: &mut Vec<BehaviorFailure>,
    reducer: &mut R,
    state: &mut R::State,
    parse: impl Fn(&str) -> Option<R::Action>,
) {
    for text in &b.sequence {
        match parse(text) {
            Some(action) => {
                let _ = reducer.reduce(state, action);
            }
            None => failures.push(BehaviorFailure {
                name: b.name.clone(),
                message: format!("解釈できない操作: {text}"),
            }),
        }
    }
}

/// 期待値 `名前=値` を、状態から求めた `(名前, 値)` の表と照合する。
fn check_expected(
    b: &BehaviorTest,
    failures: &mut Vec<BehaviorFailure>,
    actual: &[(&str, String)],
) {
    for exp in &b.expected {
        let matched = exp.split_once('=').is_some_and(|(name, value)| {
            actual
                .iter()
                .any(|(key, found)| *key == name.trim() && found == value.trim())
        });
        if !matched {
            failures.push(BehaviorFailure {
                name: b.name.clone(),
                message: format!("期待値: {exp}, 実際: {actual:?}"),
            });
        }
    }
}

/// 操作列: `Open`, `Close`。期待値: `open=真偽`。
fn behavior_alert_banner(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut state = AlertBannerState::new("Test");
    apply_all(
        b,
        failures,
        &mut AlertBanner,
        &mut state,
        |text| match text {
            "Open" => Some(AlertBannerAction::Open),
            "Close" => Some(AlertBannerAction::Close),
            _ => None,
        },
    );
    check_expected(b, failures, &[("open", state.is_open().to_string())]);
}

/// 初期値: `secondary`, `cancel` (真ならそのラベルを持つ)。操作列: `Open`, `Confirm`, `Secondary`, `Cancel`。
/// 期待値: `open=真偽`。
fn behavior_alert_dialog(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut state = AlertDialogState::new("Test", "Test");
    if initial_flag(b, "secondary") {
        state = state.with_secondary("Secondary");
    }
    if initial_flag(b, "cancel") {
        state = state.with_cancel("Cancel");
    }
    apply_all(
        b,
        failures,
        &mut AlertDialog,
        &mut state,
        |text| match text {
            "Open" => Some(AlertDialogAction::Open),
            "Confirm" => Some(AlertDialogAction::Confirm),
            "Secondary" => Some(AlertDialogAction::Secondary),
            "Cancel" => Some(AlertDialogAction::Cancel),
            _ => None,
        },
    );
    check_expected(b, failures, &[("open", state.is_open().to_string())]);
}

/// 操作列: `Open`, `Close`。期待値: `open=真偽`。
fn behavior_underlay(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut state = UnderlayState::new();
    apply_all(b, failures, &mut Underlay, &mut state, |text| match text {
        "Open" => Some(UnderlayAction::Open),
        "Close" => Some(UnderlayAction::Close),
        _ => None,
    });
    check_expected(b, failures, &[("open", state.is_open().to_string())]);
}

/// 初期値: `kind` (`default`, `fullscreen`, `takeover`)。操作列: `Open`, `Close`。
/// 期待値: `open=真偽`、`rect=x,y,幅,高さ` (画面 800x600、内容 400x200 の場合の内容の矩形)。
fn behavior_modal(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let kind = match b.initial.get("kind").map(String::as_str) {
        Some("fullscreen") => ModalKind::Fullscreen,
        Some("takeover") => ModalKind::FullscreenTakeover,
        _ => ModalKind::Default,
    };
    let mut state = ModalState::new(kind);
    apply_all(b, failures, &mut Modal, &mut state, |text| match text {
        "Open" => Some(ModalAction::Open),
        "Close" => Some(ModalAction::Close),
        _ => None,
    });
    let rect = state
        .content_rect([800.0, 600.0], [400.0, 200.0])
        .map(|value| value.to_string())
        .join(",");
    check_expected(
        b,
        failures,
        &[("open", state.is_open().to_string()), ("rect", rect)],
    );
}

/// 操作列: `Toggle`, `Open`, `Close`, `SetDisabled(真偽)`。期待値: `open=真偽`, `disabled=真偽`。
fn behavior_contextual_help(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut state = ContextualHelpState::new("Test", "Test");
    apply_all(b, failures, &mut ContextualHelp, &mut state, |text| {
        let (name, args) = call(text)?;
        match name {
            "Toggle" => Some(ContextualHelpAction::Toggle),
            "Open" => Some(ContextualHelpAction::Open),
            "Close" => Some(ContextualHelpAction::Close),
            "SetDisabled" => Some(ContextualHelpAction::SetDisabled(flag_arg(args)?)),
            _ => None,
        }
    });
    check_expected(
        b,
        failures,
        &[
            ("open", state.is_open().to_string()),
            ("disabled", state.is_disabled().to_string()),
        ],
    );
}

/// 操作列: `SetLayout(vertical|horizontal)`。期待値: `layout=vertical|horizontal`。
fn behavior_field_group(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut state = FieldGroupState::new();
    apply_all(b, failures, &mut FieldGroup, &mut state, |text| {
        let (name, args) = call(text)?;
        match (name, args.trim()) {
            ("SetLayout", "vertical") => {
                Some(FieldGroupAction::SetLayout(FieldGroupLayout::Vertical))
            }
            ("SetLayout", "horizontal") => {
                Some(FieldGroupAction::SetLayout(FieldGroupLayout::Horizontal))
            }
            _ => None,
        }
    });
    let layout = match state.layout {
        FieldGroupLayout::Vertical => "vertical",
        FieldGroupLayout::Horizontal => "horizontal",
    };
    check_expected(b, failures, &[("layout", layout.to_string())]);
}

fn tags_action(text: &str) -> Option<TagsAction> {
    let (name, args) = call(text)?;
    match name {
        "Remove" => Some(TagsAction::Remove(args.trim().parse().ok()?)),
        "Add" => Some(TagsAction::Add(args.trim().to_owned())),
        "SetFocused" => Some(TagsAction::SetFocused(match args.trim() {
            "none" => None,
            index => Some(index.parse().ok()?),
        })),
        "FocusNext" => Some(TagsAction::FocusNext),
        "FocusPrevious" => Some(TagsAction::FocusPrevious),
        "DeleteFocused" => Some(TagsAction::DeleteFocused),
        "SetDisabled" => Some(TagsAction::SetDisabled(flag_arg(args)?)),
        _ => None,
    }
}

/// 初期値: `items` (`a,b,c`)、`fixed` (削除できない項目の添字 `1,2`)。
/// 操作列: `Remove(添字)`, `Add(ラベル)`, `SetFocused(添字|none)`, `FocusNext`, `FocusPrevious`,
/// `DeleteFocused`, `SetDisabled(真偽)`。期待値: `count`, `labels` (`,` 区切り), `focused` (`none` か添字), `disabled`。
/// `"r,g,b,a"` を RGBA にする。要素数が 4 でなければ `None`。
fn rgba_arg(args: &str) -> Option<[f32; 4]> {
    let mut parts = args.split(',').map(|part| part.trim().parse::<f32>().ok());
    let color = [
        parts.next()??,
        parts.next()??,
        parts.next()??,
        parts.next()??,
    ];
    parts.next().is_none().then_some(color)
}

fn rgba_text(color: [f32; 4]) -> String {
    color.map(|channel| channel.to_string()).join(",")
}

fn coachmark_action(text: &str) -> Option<CoachmarkAction> {
    match text {
        "Next" => Some(CoachmarkAction::Next),
        "Previous" => Some(CoachmarkAction::Previous),
        "Open" => Some(CoachmarkAction::Open),
        "Close" => Some(CoachmarkAction::Close),
        _ => None,
    }
}

fn behavior_coachmark(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let total = b
        .initial
        .get("total")
        .and_then(|value| value.parse::<usize>().ok())
        .unwrap_or(3);
    let mut state = CoachmarkState::new("Title", "Description", total);
    apply_all(b, failures, &mut Coachmark, &mut state, coachmark_action);
    check_expected(
        b,
        failures,
        &[
            ("step", state.step().to_string()),
            ("total", state.total().to_string()),
            ("open", state.is_open().to_string()),
            ("last", state.is_last().to_string()),
            ("page", state.page_text()),
        ],
    );
}

fn color_handle_action(text: &str) -> Option<ColorHandleAction> {
    let (name, args) = call(text)?;
    match name {
        "SetColor" => Some(ColorHandleAction::SetColor(rgba_arg(args)?)),
        "SetFocused" => Some(ColorHandleAction::SetFocused(flag_arg(args)?)),
        "SetDisabled" => Some(ColorHandleAction::SetDisabled(flag_arg(args)?)),
        _ => None,
    }
}

fn behavior_color_handle(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut state = ColorHandleState::new([0.0, 0.0, 0.0, 1.0]);
    apply_all(
        b,
        failures,
        &mut ColorHandle,
        &mut state,
        color_handle_action,
    );
    check_expected(
        b,
        failures,
        &[
            ("color", rgba_text(state.color)),
            ("focused", state.is_focused().to_string()),
            ("disabled", state.is_disabled().to_string()),
        ],
    );
}

fn color_loupe_action(text: &str) -> Option<ColorLoupeAction> {
    let (name, args) = call(text)?;
    match name {
        "Open" => Some(ColorLoupeAction::Open),
        "Close" => Some(ColorLoupeAction::Close),
        "SetColor" => Some(ColorLoupeAction::SetColor(rgba_arg(args)?)),
        _ => None,
    }
}

fn behavior_color_loupe(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut state = ColorLoupeState::new([0.0, 0.0, 0.0, 1.0]);
    apply_all(b, failures, &mut ColorLoupe, &mut state, color_loupe_action);
    check_expected(
        b,
        failures,
        &[
            ("color", rgba_text(state.color)),
            ("open", state.is_open().to_string()),
        ],
    );
}

fn thumbnail_action(text: &str) -> Option<ThumbnailAction> {
    let (name, args) = call(text)?;
    match name {
        "SetDisabled" => Some(ThumbnailAction::SetDisabled(flag_arg(args)?)),
        "SetFill" => Some(ThumbnailAction::SetFill(rgba_arg(args)?)),
        _ => None,
    }
}

fn behavior_thumbnail(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut state = ThumbnailState::new("Cover", [0.0, 0.0, 0.0, 1.0]);
    apply_all(b, failures, &mut Thumbnail, &mut state, thumbnail_action);
    check_expected(
        b,
        failures,
        &[
            ("fill", rgba_text(state.fill)),
            ("disabled", state.is_disabled().to_string()),
        ],
    );
}

fn behavior_tags(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let fixed = b.initial.get("fixed").map_or_else(Vec::new, |v| indexes(v));
    let labels = b.initial.get("items").map_or("", String::as_str);
    let mut state = labels
        .split(',')
        .filter(|label| !label.is_empty())
        .enumerate()
        .fold(TagsState::new(), |state, (index, label)| {
            state.with_item(label, !fixed.contains(&index))
        });
    apply_all(b, failures, &mut Tags, &mut state, tags_action);
    let names = state
        .items
        .iter()
        .map(|item| item.label.as_str())
        .collect::<Vec<_>>()
        .join(",");
    check_expected(
        b,
        failures,
        &[
            ("count", state.items.len().to_string()),
            ("labels", names),
            (
                "focused",
                state
                    .focused()
                    .map_or_else(|| "none".to_owned(), |index| index.to_string()),
            ),
            ("disabled", state.is_disabled().to_string()),
        ],
    );
}

/// 操作列: `SetHovered(真偽)`, `SetFocused(真偽)`, `SetActive(真偽)`, `SetDisabled(真偽)`, `Click`。
/// 期待値: `hovered`, `focused`, `active`, `disabled` の各 `=真偽`。
fn behavior_infield_button(
    b: &BehaviorTest,
    failures: &mut Vec<BehaviorFailure>,
    mut state: InfieldButtonState,
) {
    apply_all(b, failures, &mut InfieldButton, &mut state, |text| {
        let (name, args) = call(text)?;
        match name {
            "SetHovered" => Some(InfieldButtonAction::SetHovered(flag_arg(args)?)),
            "SetFocused" => Some(InfieldButtonAction::SetFocused(flag_arg(args)?)),
            "SetActive" => Some(InfieldButtonAction::SetActive(flag_arg(args)?)),
            "SetDisabled" => Some(InfieldButtonAction::SetDisabled(flag_arg(args)?)),
            "Click" => Some(InfieldButtonAction::Click),
            _ => None,
        }
    });
    check_expected(
        b,
        failures,
        &[
            ("hovered", state.hovered.to_string()),
            ("focused", state.focused.to_string()),
            ("active", state.active.to_string()),
            ("disabled", state.disabled.to_string()),
        ],
    );
}

/// 挙動テストを実行する。
#[must_use]
pub fn run_behavior_tests(spec: &Spec) -> Vec<BehaviorFailure> {
    let mut failures = Vec::new();

    for b in &spec.behaviors {
        match spec.meta.component.as_str() {
            "Button" => behavior_button(b, &mut failures),
            "ActionButton" => behavior_action_button(b, &mut failures),
            "Link" => behavior_link(b, &mut failures),
            "ProgressBar" => behavior_progress_bar(b, &mut failures),
            "ProgressCircle" => behavior_progress_circle(b, &mut failures),
            "Checkbox" => behavior_checkbox(b, &mut failures),
            "Radio" => behavior_radio(b, &mut failures),
            "Switch" => behavior_switch(b, &mut failures),
            "Slider" => behavior_slider(b, &mut failures),
            "TextField" => behavior_text_field(b, &mut failures),
            "ScrollView" => behavior_scroll_view(b, &mut failures),
            "Search" => behavior_search(b, &mut failures),
            "NumberField" => behavior_number_field(b, &mut failures),
            "Overlay" => behavior_overlay(b, &mut failures),
            "Popover" => behavior_popover(b, &mut failures),
            "Tooltip" => behavior_tooltip(b, &mut failures),
            "Menu" => behavior_menu(b, &mut failures),
            "ContextMenu" => behavior_context_menu(b, &mut failures),
            "ActionMenu" => behavior_action_menu(b, &mut failures),
            "MenuBar" => behavior_menu_bar(b, &mut failures),
            "Picker" => behavior_picker(b, &mut failures),
            "Combobox" => behavior_combobox(b, &mut failures),
            "Dialog" => behavior_dialog(b, &mut failures),
            "Toast" => behavior_toast(b, &mut failures),
            "Tray" => behavior_tray(b, &mut failures),
            "Accordion" => behavior_accordion(b, &mut failures),
            "Avatar" => behavior_avatar(b, &mut failures),
            "Breadcrumbs" => behavior_breadcrumbs(b, &mut failures),
            "Card" => behavior_card(b, &mut failures),
            "Sidenav" => behavior_sidenav(b, &mut failures),
            "SplitView" => behavior_split_view(b, &mut failures),
            "Table" => behavior_table(b, &mut failures),
            "ListView" => behavior_list_view(b, &mut failures),
            "TreeView" => behavior_tree_view(b, &mut failures),
            "Tabs" => behavior_tabs(b, &mut failures),
            "TopNav" => behavior_top_nav(b, &mut failures),
            "ColorArea" => behavior_color_area(b, &mut failures),
            "ColorSlider" => behavior_color_slider(b, &mut failures),
            "ColorWheel" => behavior_color_wheel(b, &mut failures),
            "ColorField" => behavior_color_field(b, &mut failures),
            "Swatch" => behavior_swatch(b, &mut failures),
            "SwatchGroup" => behavior_swatch_group(b, &mut failures),
            component @ ("ActionGroup" | "ToggleButtonGroup" | "ActionButtonGroup") => {
                behavior_action_group(component, b, &mut failures);
            }
            "ButtonGroup" => behavior_button_group(b, &mut failures),
            "CloseButton" => behavior_close_button(b, &mut failures),
            "ActionBar" => behavior_action_bar(b, &mut failures),
            "RangeSlider" => behavior_range_slider(b, &mut failures),
            "Meter" => behavior_meter(b, &mut failures),
            "Dropzone" => behavior_dropzone(b, &mut failures),
            "LevelMeter" => behavior_level_meter(b, &mut failures),
            "AlertBanner" => behavior_alert_banner(b, &mut failures),
            "AlertDialog" => behavior_alert_dialog(b, &mut failures),
            "Underlay" => behavior_underlay(b, &mut failures),
            "Modal" => behavior_modal(b, &mut failures),
            "ContextualHelp" => behavior_contextual_help(b, &mut failures),
            "FieldGroup" => behavior_field_group(b, &mut failures),
            "Tags" => behavior_tags(b, &mut failures),
            "Coachmark" => behavior_coachmark(b, &mut failures),
            "ColorHandle" => behavior_color_handle(b, &mut failures),
            "ColorLoupe" => behavior_color_loupe(b, &mut failures),
            "Thumbnail" => behavior_thumbnail(b, &mut failures),
            "ClearButton" => {
                behavior_infield_button(b, &mut failures, InfieldButtonState::clear());
            }
            "PickerButton" => {
                behavior_infield_button(b, &mut failures, InfieldButtonState::picker());
            }
            "InfieldButton" => behavior_infield_button(
                b,
                &mut failures,
                InfieldButtonState::new(InfieldButtonKind::Icon(IconName::Add)),
            ),
            _ => {}
        }
    }

    failures
}
