//! スロット (ホストが並べる部品の種類) からウィジェットを引く表と、表を介した共通の操作。

use std::fmt::Debug;
use std::path::PathBuf;

use contixion_core::Reducer;
use contixion_input::{ImeEvent, Input, Key, TextInputAction, TextInputState};
use contixion_layout::Layout;

use crate::host::Ui;
use crate::item::{INERT_ITEM, Part, PartSite, VIRTUAL_SCROLL, is_disclosure, popup_item, row_of};
use crate::pointer::{Activatable, Draggable, ItemInteractive, MenuSurface, Ordinal, SidePress};
use crate::popup::Popups;
use crate::text_edit::TextEdit;
use crate::tokens::{Scale, Theme};
use crate::virtual_list::{Followup, Release, Rows, VirtualScroll};
use crate::widgets::FILES;
use crate::widgets::host::{DRAG_THRESHOLD, DragPayload, Target, edge_scroll};
use crate::widgets::view::Built;
use crate::widgets::{
    AccordionState, BreadcrumbsState, CardState, CheckboxState, CloseButtonState, ColorAreaState,
    ColorFieldState, ColorSliderState, ColorWheelState, DialogState, MeterState, NumberFieldState,
    OverlayState, PopoverState, ProgressBarState, ProgressCircleState, RadioState, SearchState,
    SidenavState, SplitViewState, SwatchState, SwitchState, TabsState, TextFieldState, ToastState,
    TooltipState, TopNavState, TrayState, View,
};
use crate::widgets::{
    ActionBar, ActionBarAction, ActionBarState, ActionButton, ActionButtonAction,
    ActionButtonState, ActionGroup, ActionGroupAction, ActionGroupState, ActionMenu,
    ActionMenuAction, ActionMenuState, Button, ButtonAction, ButtonGroup, ButtonGroupAction,
    ButtonGroupState, ButtonState, CloseButtonAction, Combobox, ComboboxAction, ComboboxState,
    ContextMenu, ContextMenuAction, ContextMenuState, Dropzone, DropzoneAction, DropzoneState,
    Interactive, LevelMeter, LevelMeterAction, LevelMeterState, Link, LinkAction, LinkState,
    ListView, ListViewAction, ListViewState, Menu, MenuAction, MenuBar, MenuBarAction,
    MenuBarState, MenuState, Modifiers, Picker, PickerAction, PickerState, RangeSlider,
    RangeSliderAction, RangeSliderState, ScrollAxis, ScrollDir, ScrollPart, ScrollView,
    ScrollViewAction, ScrollViewState, Slider, SliderAction, SliderState, SwatchGroup,
    SwatchGroupAction, SwatchGroupState, Table, TableAction, TableState, TreeView, TreeViewAction,
    TreeViewState,
};

/// スロットの性質。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Capability {
    /// IME を有効にする文字入力欄。
    Ime,
    /// 文字入力欄。
    Text,
    /// キー操作のためフォーカスを持つ仮想化リスト。
    List,
    /// 仮想化された行を持つウィジェット。
    Virtual,
    /// 閉じた状態で寸法を持たないため、カード全体を操作対象にする。
    Card,
    /// 押下から解放まで、ポインタ位置で値を決める。
    Drag,
    /// メニューの層を持つ面。宣言順が層の順になる。
    Layer,
    /// 閉じていてもキー操作で受けられる面。`Layer` と併せて宣言する。
    Keyboard,
}

/// ホストが並べる部品の種類。宣言順の全種類と性質を持つ。
pub trait SlotKey: Copy + Eq + Debug + 'static {
    /// 宣言順の全種類。`WidgetId` の上位 8 bit はこの添字 + 1。
    const ALL: &'static [Self];

    fn capabilities(self) -> &'static [Capability];

    #[must_use]
    fn can(self, capability: Capability) -> bool {
        self.capabilities().contains(&capability)
    }
}

/// ヒット対象の識別子。`View::target` の `tag` に符号化される。
/// 種類の序数 + 1 を上位 8 bit、項目の序数 + 1 を下位 24 bit に持ち、項目部 0 はウィジェット全体を指す。
/// 上位 8 bit が 0 の `tag` はウィジェット内部の部位であり、ホストの対象ではない。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WidgetId(u32);

impl WidgetId {
    /// 項目部の最大値 (24 bit)。
    pub const ITEM_MAX: u32 = 0x00FF_FFFF;

    #[must_use]
    pub fn new<S: SlotKey>(slot: S, item: Option<usize>) -> Self {
        let ordinal = S::ALL
            .iter()
            .position(|&candidate| candidate == slot)
            .map_or(0, |at| u32::try_from(at + 1).unwrap_or(0));
        let item = item.map_or(0, |i| {
            u32::try_from(i + 1).map_or(Self::ITEM_MAX, |n| n.min(Self::ITEM_MAX))
        });
        Self((ordinal << 24) | item)
    }

    /// `tag` がホストの対象なら、その識別子。
    #[must_use]
    pub const fn from_tag(tag: u32) -> Option<Self> {
        if tag >> 24 == 0 {
            None
        } else {
            Some(Self(tag))
        }
    }

    #[must_use]
    pub const fn tag(self) -> u32 {
        self.0
    }

    #[must_use]
    pub fn slot<S: SlotKey>(self) -> Option<S> {
        let ordinal = usize::try_from((self.0 >> 24).checked_sub(1)?).ok()?;
        S::ALL.get(ordinal).copied()
    }

    #[must_use]
    pub fn item(self) -> Option<usize> {
        (self.0 & Self::ITEM_MAX)
            .checked_sub(1)
            .and_then(|n| usize::try_from(n).ok())
    }
}

/// 直前のフレームのヒット判定の結果。`widget` はウィジェットの根の `Tree` 添字。
#[derive(Debug, Clone, Copy)]
pub struct Hit<S> {
    pub slot: S,
    pub item: Option<usize>,
    pub widget: usize,
    pub target: Target,
}

/// `[x, y]` の `axis` 方向の成分。
#[must_use]
pub const fn along(axis: ScrollAxis, [x, y]: [f32; 2]) -> f32 {
    match axis {
        ScrollAxis::Horizontal => x,
        ScrollAxis::Vertical => y,
    }
}

/// 窓を `None`、内容を 0 から数える `ScrollView` の部位の項目。
#[must_use]
pub const fn scroll_item(part: ScrollPart) -> Option<usize> {
    match part {
        ScrollPart::Viewport => None,
        ScrollPart::Content => Some(0),
        ScrollPart::Track(ScrollAxis::Vertical) => Some(1),
        ScrollPart::Thumb(ScrollAxis::Vertical) => Some(2),
        ScrollPart::Track(ScrollAxis::Horizontal) => Some(3),
        ScrollPart::Thumb(ScrollAxis::Horizontal) => Some(4),
    }
}

/// 窓も 0 から数える `ScrollView` の部位の項目。
#[must_use]
const fn demo_item(part: ScrollPart) -> usize {
    match part {
        ScrollPart::Viewport => 0,
        ScrollPart::Content => 1,
        ScrollPart::Track(ScrollAxis::Vertical) => 2,
        ScrollPart::Thumb(ScrollAxis::Vertical) => 3,
        ScrollPart::Track(ScrollAxis::Horizontal) => 4,
        ScrollPart::Thumb(ScrollAxis::Horizontal) => 5,
    }
}

const SCROLL_PARTS: [ScrollPart; 6] = [
    ScrollPart::Viewport,
    ScrollPart::Content,
    ScrollPart::Track(ScrollAxis::Vertical),
    ScrollPart::Thumb(ScrollAxis::Vertical),
    ScrollPart::Track(ScrollAxis::Horizontal),
    ScrollPart::Thumb(ScrollAxis::Horizontal),
];

/// つまみとトラックを持つ `ScrollViewState` の持ち主。`base` が `None` なら `scroll_item`、
/// `Some(base)` なら `base + demo_item` を項目にする。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScrollHost<S> {
    pub slot: S,
    base: Option<usize>,
}

impl<S: SlotKey> ScrollHost<S> {
    #[must_use]
    pub const fn page(slot: S) -> Self {
        Self { slot, base: None }
    }

    /// 項目を `base + demo_item` で数える持ち主。
    #[must_use]
    const fn offset(slot: S, base: usize) -> Self {
        Self {
            slot,
            base: Some(base),
        }
    }

    /// 部品の中に埋め込んだ `ScrollView` の持ち主。
    #[must_use]
    pub const fn embedded(slot: S) -> Self {
        Self::offset(slot, 0)
    }

    /// 仮想化リストの窓の持ち主。
    #[must_use]
    pub const fn window(slot: S) -> Self {
        Self::offset(slot, VIRTUAL_SCROLL)
    }

    /// ページ全体のスクロール部品か。
    #[must_use]
    pub const fn is_page(self) -> bool {
        self.base.is_none()
    }

    /// `part` の `WidgetId` の項目。
    #[must_use]
    pub const fn item(self, part: ScrollPart) -> Option<usize> {
        match self.base {
            None => scroll_item(part),
            Some(base) => Some(base + demo_item(part)),
        }
    }

    /// `part` の `tag`。
    #[must_use]
    pub fn tag(self, part: ScrollPart) -> u32 {
        WidgetId::new(self.slot, self.item(part)).tag()
    }

    /// `hosts` のうち、`slot` の `item` が指す持ち主と部位。
    #[must_use]
    pub fn of(hosts: &[Self], slot: S, item: Option<usize>) -> Option<(Self, ScrollPart)> {
        hosts
            .iter()
            .filter(|host| host.slot == slot)
            .find_map(|&host| {
                SCROLL_PARTS
                    .into_iter()
                    .find(|&part| host.item(part) == item)
                    .map(|part| (host, part))
            })
    }
}

/// 開閉する候補の面を持つ欄。
pub trait Dropdown {
    fn is_open(&self) -> bool;
    fn toggle(&mut self);
    /// 候補 `label` を選んで確定する。
    fn commit(&mut self, label: String);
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
    NumberFieldState { interactive, hover, text_edit, side_press }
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

/// `Input` が単独のキーなら `Key`。半角空白の文字入力は `Key::Character(' ')` として扱う。
#[must_use]
pub fn space_key(input: &Input) -> Option<Key> {
    match input {
        Input::Key { key, .. } => Some(*key),
        Input::Text(text) if text == " " => Some(Key::Character(' ')),
        _ => None,
    }
}

/// 矢印・Page キー `key` の、`axis` 方向の `ScrollViewAction`。
#[must_use]
pub const fn scroll_key_action(key: Key, axis: ScrollAxis) -> Option<ScrollViewAction> {
    Some(match key {
        Key::ArrowUp => ScrollViewAction::Step {
            axis,
            dir: ScrollDir::Backward,
        },
        Key::ArrowDown => ScrollViewAction::Step {
            axis,
            dir: ScrollDir::Forward,
        },
        Key::PageUp => ScrollViewAction::Page {
            axis,
            dir: ScrollDir::Backward,
        },
        Key::PageDown => ScrollViewAction::Page {
            axis,
            dir: ScrollDir::Forward,
        },
        _ => return None,
    })
}

/// `chain` を先頭から順に試し、入力を消費した最初のもので止める。
pub fn first_consumed<T>(
    host: &mut T,
    input: &Input,
    chain: &[fn(&mut T, &Input) -> bool],
) -> bool {
    chain.iter().any(|handler| handler(host, input))
}

/// 荷を受ける全部品へ `visit` を呼ぶ。
fn visit_drop_targets<W: Widgets + ?Sized>(
    host: &mut W,
    mut visit: impl FnMut(W::Slot, &mut dyn DropTarget),
) {
    for &slot in <W::Slot as SlotKey>::ALL {
        if let Some(target) = host.widget_mut(slot).and_then(Widget::drop_target) {
            visit(slot, target);
        }
    }
}

/// ポインタの下で `payload` が落ちた先。荷を受ける部品なら `drop_in` まで行う。
fn land_drag<W: Widgets + ?Sized>(host: &mut W, payload: DragPayload) -> Option<DragEnd<W::Slot>> {
    let slot = host.ui().hot?;
    if let Some(target) = host.widget_mut(slot).and_then(Widget::drop_target) {
        if !target.accepts(payload.kind) {
            return None;
        }
        target.drop_in(payload.kind);
        return Some(DragEnd::Accepted { slot, payload });
    }
    let target = host.ui().hot_item.filter(|&item| item < VIRTUAL_SCROLL)?;
    host.widget_mut(slot)
        .is_some_and(|widget| widget.rows().is_some())
        .then_some(DragEnd::OverRow {
            slot,
            target,
            payload,
        })
}

/// 種類から状態を引く表。`widget_table!` が作る。表の上の共通操作を既定で持つ。
pub trait Widgets {
    type Slot: SlotKey;

    fn widget(&self, slot: Self::Slot) -> Option<&dyn Widget>;

    fn widget_mut(&mut self, slot: Self::Slot) -> Option<&mut dyn Widget>;

    fn ui(&self) -> &Ui<Self::Slot>;

    fn ui_mut(&mut self) -> &mut Ui<Self::Slot>;

    /// 押下・ドラッグを受けるスクロール部品の持ち主。
    fn scroll_hosts(&self) -> &'static [ScrollHost<Self::Slot>] {
        &[]
    }

    /// 欄とは別の状態が持つ候補のメニュー。
    fn menu_mut(&mut self, _slot: Self::Slot) -> Option<&mut dyn MenuSurface> {
        None
    }

    fn interactive_mut(&mut self, slot: Self::Slot) -> Option<&mut dyn Interactive> {
        self.widget_mut(slot)?.interactive()
    }

    fn activatable_mut(&mut self, slot: Self::Slot) -> Option<&mut dyn Activatable> {
        self.widget_mut(slot)?.activatable()
    }

    fn draggable_mut(&mut self, slot: Self::Slot) -> Option<&mut dyn Draggable> {
        self.widget_mut(slot)?.draggable()
    }

    fn ordinal_mut(&mut self, slot: Self::Slot) -> Option<&mut dyn Ordinal> {
        self.widget_mut(slot)?.ordinal()
    }

    fn item_mut(&mut self, slot: Self::Slot) -> Option<&mut dyn ItemInteractive> {
        self.widget_mut(slot)?.item_interactive()
    }

    fn surface_mut(&mut self, slot: Self::Slot) -> Option<&mut dyn MenuSurface> {
        if self.menu_mut(slot).is_some() {
            return self.menu_mut(slot);
        }
        self.widget_mut(slot)?.menu_surface()
    }

    /// ウィジェット全体と、項目ごとの子 (`Widget::item_children`) をヒット対象にする。
    fn target_widget(&self, slot: Self::Slot, widget: View) -> View {
        let mut widget = widget.target(WidgetId::new(slot, None).tag());
        if let Some(items) = self
            .widget(slot)
            .and_then(|state| state.item_children(&mut widget))
        {
            for (index, item) in items.iter_mut().enumerate() {
                item.target = Some(WidgetId::new(slot, Some(index)).tag());
            }
        }
        widget
    }

    /// `slot` のカード `card` と、その中のウィジェット `widget` をヒット対象にする。
    /// `Capability::Card` の種類はカード全体が対象で、それ以外はウィジェットが対象 (`target_widget`)。
    fn target_card(&self, slot: Self::Slot, card: View, widget: View) -> (View, View) {
        if slot.can(Capability::Card) {
            (card.target(WidgetId::new(slot, None).tag()), widget)
        } else {
            (card, self.target_widget(slot, widget))
        }
    }

    /// 開いているメニューの面と候補の面の複製を、基準の矩形とともに集める。基準は直前のフレームの矩形。
    fn popups(&mut self) -> Popups<Self::Slot> {
        <Self::Slot as SlotKey>::ALL
            .iter()
            .filter_map(|&slot| {
                let dropdown = self.dropdown_open(slot);
                let surface = self.surface_mut(slot)?;
                if !(dropdown || surface.is_open()) {
                    return None;
                }
                let item = surface.anchor_item();
                let popup = surface.popup()?;
                Some((slot, self.ui().anchor_of(slot, item), popup))
            })
            .collect()
    }

    fn text_edit(&self, slot: Self::Slot) -> Option<&dyn TextEdit> {
        self.widget(slot)?.text_edit()
    }

    fn text_edit_mut(&mut self, slot: Self::Slot) -> Option<&mut dyn TextEdit> {
        self.widget_mut(slot)?.text_edit_mut()
    }

    fn group(&self, slot: Self::Slot) -> Option<&ActionGroupState> {
        self.widget(slot)?.group()
    }

    fn group_mut(&mut self, slot: Self::Slot) -> Option<&mut ActionGroupState> {
        self.widget_mut(slot)?.group_mut()
    }

    fn text_input(&self, slot: Self::Slot) -> Option<&TextInputState> {
        self.text_edit(slot).map(TextEdit::input)
    }

    fn send_text(&mut self, slot: Self::Slot, action: TextInputAction) {
        if let Some(edit) = self.text_edit_mut(slot) {
            edit.dispatch(action);
        }
    }

    /// `slot` の押下の解放で切り替わる状態を切り替える。持たなければ `false`。
    fn activate_widget(&mut self, slot: Self::Slot) -> bool {
        self.activatable_mut(slot)
            .map(Activatable::activate)
            .is_some()
    }

    /// `slot` を、ポインタ位置 `point` の値へ動かす。値を決める領域は `Draggable::area_item` が指す。
    fn drag_widget(&mut self, slot: Self::Slot, point: [f32; 2], scale: crate::tokens::Scale) {
        let Some(item) = self.draggable_mut(slot).map(|widget| widget.area_item()) else {
            return;
        };
        let Some(area) = self.ui().rect_of(slot, item) else {
            return;
        };
        if let Some(widget) = self.draggable_mut(slot) {
            widget.drag_to(area, point, scale);
        }
    }

    /// 押下の配送。性質から、候補の欄・項目・メニュー・行・切替の順に振り分ける。
    /// 状態で完結しない分は、アプリへの出来事として返す。
    fn press_item(&mut self, hit: Hit<Self::Slot>) -> Option<PointerEvent<Self::Slot>> {
        let slot = hit.slot;
        if slot.can(Capability::Virtual) {
            return Some(PointerEvent::Rows(hit));
        }
        if self.has_items(slot) {
            match hit.item {
                Some(ordinal) => {
                    let modifiers = self.shift_modifiers();
                    if !self.select_ordinal(slot, ordinal)
                        && let Some(group) = self.group_mut(slot)
                    {
                        group.send(ActionGroupAction::Select {
                            index: ordinal,
                            modifiers,
                        });
                    }
                }
                None => {
                    self.activate_widget(slot);
                }
            }
            return Some(PointerEvent::Item {
                slot,
                item: hit.item,
            });
        }
        if self
            .widget(slot)
            .is_some_and(|widget| widget.dropdown().is_some())
        {
            self.toggle_dropdown(slot);
            return None;
        }
        if self.surface_mut(slot).is_some() {
            self.activate_menu(hit);
            return None;
        }
        self.activate_widget(slot)
            .then_some(PointerEvent::Activated(slot))
    }

    /// `slot` が、子の序数で押す項目を持つか。`ordinal` か選択グループを持つ状態。
    fn has_items(&mut self, slot: Self::Slot) -> bool {
        self.ordinal_mut(slot).is_some() || self.group_mut(slot).is_some()
    }

    /// `slot` の子の `ordinal` 番目を選ぶ。持たなければ `false`。
    fn select_ordinal(&mut self, slot: Self::Slot, ordinal: usize) -> bool {
        self.ordinal_mut(slot)
            .map(|widget| widget.select_ordinal(ordinal))
            .is_some()
    }

    /// 端のボタンの押下を消費したら `true`。
    fn press_side(&mut self, slot: Self::Slot, upper: bool) -> bool {
        self.widget_mut(slot)
            .and_then(Widget::side_press)
            .is_some_and(|widget| widget.press_side(upper))
    }

    /// 候補の面が開いているか。
    fn dropdown_open(&self, slot: Self::Slot) -> bool {
        self.widget(slot)
            .and_then(Widget::dropdown)
            .is_some_and(Dropdown::is_open)
    }

    fn toggle_dropdown(&mut self, slot: Self::Slot) {
        if let Some(dropdown) = self.widget_mut(slot).and_then(Widget::dropdown_mut) {
            dropdown.toggle();
        }
    }

    /// 候補の面の項目 `index` を選び、欄へ確定する。
    fn select_dropdown(&mut self, slot: Self::Slot, index: usize) {
        let Some(menu) = self.menu_mut(slot) else {
            return;
        };
        menu.activate(0, index);
        let Some(label) = menu.take_label() else {
            return;
        };
        if let Some(dropdown) = self.widget_mut(slot).and_then(Widget::dropdown_mut) {
            dropdown.commit(label);
        }
    }

    /// 開いている候補の面のうち、`inside` の外にあるものを閉じる。
    fn dismiss_dropdowns(&mut self, inside: Option<Self::Slot>) {
        for &slot in <Self::Slot as SlotKey>::ALL {
            if self.dropdown_open(slot) && inside != Some(slot) {
                self.toggle_dropdown(slot);
            }
        }
    }

    /// ポインタが `hot` の種類の上にあるとして、全ウィジェットのホバーを揃える。
    fn hover_all(&mut self, hot: Option<Self::Slot>) {
        for &slot in <Self::Slot as SlotKey>::ALL {
            if let Some(widget) = self.widget_mut(slot) {
                widget.hover(hot == Some(slot));
            }
        }
    }

    /// `hot` の種類の `item` だけを項目単位のホバーにし、他の項目のホバーを外す。
    fn hover_items(&mut self, hot: Option<Self::Slot>, item: Option<usize>) {
        for &slot in <Self::Slot as SlotKey>::ALL {
            let at = if hot == Some(slot) { item } else { None };
            if let Some(widget) = self.widget_mut(slot) {
                widget.hover_item(at);
            }
        }
    }

    fn hold_widget(&mut self, slot: Self::Slot, item: Option<usize>, on: bool) {
        if let Some(widget) = self.widget_mut(slot) {
            widget.hold(item, on);
        }
    }

    /// ポインタの下のヒット対象を反映する。種類と項目のホバーを揃える。
    fn track(&mut self, hit: Option<Hit<Self::Slot>>) {
        let hot = hit.map(|hit| hit.slot);
        let item = hit.and_then(|hit| hit.item);
        let changed = self.ui().hot != hot;
        let ui = self.ui_mut();
        ui.hot = hot;
        ui.hot_item = item;
        if changed {
            self.hover_all(hot);
        }
        self.hover_items(hot, item);
    }

    /// 押下を捕捉して、押下状態を各ウィジェットへ送る。
    fn begin_press(&mut self, hit: Hit<Self::Slot>) {
        self.ui_mut().pressed.begin(hit.target);
        self.hold_widget(hit.slot, hit.item, true);
    }

    /// 捕捉を解いて、押下状態を戻す。捕捉していた対象と、ポインタが同じ種類の上に残っているか。
    fn end_press(&mut self) -> Option<(Hit<Self::Slot>, bool)> {
        let hit = self.ui().captured();
        let _ = self.ui_mut().pressed.end();
        let hit = hit?;
        self.hold_widget(hit.slot, hit.item, false);
        let inside = self.ui().hot == Some(hit.slot);
        Some((hit, inside))
    }

    /// 押下の解放がポインタの上で起きた。ウィジェットが受理したら `true`。
    fn clicked(&mut self, slot: Self::Slot) -> bool {
        self.widget_mut(slot).is_some_and(Widget::clicked)
    }

    /// フォーカスを `next` へ移す。変わったら `true`。
    fn set_focus(&mut self, next: Option<Self::Slot>) -> bool {
        let old = self.ui().focus;
        if old == next {
            return false;
        }
        if let Some(slot) = old {
            self.focus_widget(slot, false);
        }
        if let Some(slot) = next {
            self.focus_widget(slot, true);
        }
        self.ui_mut().focus = next;
        true
    }

    fn focus_widget(&mut self, slot: Self::Slot, on: bool) {
        if !on && slot.can(Capability::Ime) {
            self.send_text(slot, TextInputAction::Ime(ImeEvent::Disabled));
        }
        if let Some(group) = self.group_mut(slot) {
            if !on {
                group.focused_index = None;
            }
        } else if slot.can(Capability::Text)
            && let Some(widget) = self.interactive_mut(slot)
        {
            widget.set_focused(on);
        }
    }

    /// 押下の対象に応じた、フォーカスの移し先。フォーカスを変えない対象は `None`。
    fn press_focus_target(&self, hit: Option<Hit<Self::Slot>>) -> Option<Option<Self::Slot>> {
        match hit.filter(|hit| self.takes_focus(hit.slot)) {
            None => Some(None),
            Some(hit) if self.holds_focus(hit.slot) => Some(Some(hit.slot)),
            Some(_) => None,
        }
    }

    /// 押下でフォーカスを得る種類か。
    fn takes_focus(&self, slot: Self::Slot) -> bool {
        slot.can(Capability::Text) || self.holds_focus(slot)
    }

    /// 押下でフォーカスを保ち、キーを受ける種類か。選択グループか、仮想化リスト。
    fn holds_focus(&self, slot: Self::Slot) -> bool {
        slot.can(Capability::List) || self.group(slot).is_some()
    }

    /// ページ全体をスクロールする部品の種類。
    fn page_slot(&self) -> Option<Self::Slot> {
        self.scroll_hosts()
            .iter()
            .find(|host| host.is_page())
            .map(|host| host.slot)
    }

    /// ページ全体のスクロール部品へ `action` を送る。
    fn scroll_page(&mut self, action: ScrollViewAction) {
        if let Some(page) = self
            .page_slot()
            .and_then(|slot| self.widget_mut(slot))
            .and_then(|widget| widget.scrollable())
        {
            page.scroll(action);
        }
    }

    /// ページ全体を先頭へ戻す。
    fn scroll_page_to_top(&mut self) {
        self.scroll_page(ScrollViewAction::ScrollTo([0.0, 0.0]));
    }

    /// `slot` の持ち主 (`scroll_hosts`) が `part` に付ける `tag`。持ち主でない種類は、選べない項目の `tag`。
    fn scroll_tag(&self, slot: Self::Slot, part: ScrollPart) -> u32 {
        self.scroll_hosts()
            .iter()
            .find(|host| host.slot == slot)
            .map_or_else(
                || WidgetId::new(slot, Some(INERT_ITEM)).tag(),
                |host| host.tag(part),
            )
    }

    /// `slot` のウィジェットの部位 `part` の `tag`。`view_with` の部位の引数へ渡す。
    fn part_tag<P: Part>(&self, slot: Self::Slot, part: P) -> u32 {
        match part.site() {
            PartSite::Item(item) => WidgetId::new(slot, item).tag(),
            PartSite::Scroll(part) => self.scroll_tag(slot, part),
        }
    }

    /// `slot` の `index` 番目の項目の `tag`。
    fn item_tag(slot: Self::Slot, index: usize) -> u32 {
        WidgetId::new(slot, Some(index)).tag()
    }

    /// ページ全体のスクロール部品の窓へ `content` を入れた画面。`window` は窓の寸法 (論理 px)。
    fn page_body(
        &mut self,
        theme: Theme,
        scale: Scale,
        window: [f32; 2],
        content: View,
    ) -> Option<View> {
        let host = *self.scroll_hosts().iter().find(|host| host.is_page())?;
        let scroll = self.widget_mut(host.slot)?.scrollable()?.scroll_state();
        Some(scroll.view_with(theme, scale, window, content, |part| host.tag(part)))
    }

    /// 全てのスクロール部品の窓と内容の寸法を、直前の配置から測って状態へ送る。状態が変わったら `true`。
    fn measure_scrolls(&mut self, built: &Built, layout: &Layout) -> bool {
        let sf = self.ui().dpi;
        self.scroll_hosts().iter().fold(false, |changed, host| {
            let tag = |part| host.tag(part);
            let Some(action) =
                ScrollViewAction::measured(&built.tree, layout, &built.targets, tag, sf)
            else {
                return changed;
            };
            let Some(scroll) = self.widget_mut(host.slot).and_then(Widget::scrollable) else {
                return changed;
            };
            let before = scroll.scroll_state().clone();
            scroll.scroll(action);
            changed || *scroll.scroll_state() != before
        })
    }

    /// 矢印・Page キーでページ全体を縦にスクロールする。消費したら `true`。
    fn scroll_page_key(&mut self, input: &Input) -> bool {
        let Input::Key { key, .. } = input else {
            return false;
        };
        let (Some(action), Some(slot)) = (
            scroll_key_action(*key, ScrollAxis::Vertical),
            self.page_slot(),
        ) else {
            return false;
        };
        self.send_scroll(slot, action);
        true
    }

    fn send_scroll(&mut self, slot: Self::Slot, action: ScrollViewAction) {
        if let Some(scroll) = self.widget_mut(slot).and_then(Widget::scrollable) {
            scroll.scroll(action);
        }
    }

    /// `hit` がスクロール部品なら、押下を処理して `true`。つまみは押した位置を記録し、トラックは 1 ページ動かす。
    fn press_scroll(&mut self, hosts: &[ScrollHost<Self::Slot>], hit: Hit<Self::Slot>) -> bool {
        let Some((host, part)) = ScrollHost::of(hosts, hit.slot, hit.item) else {
            return false;
        };
        let (pointer, dpi) = (self.ui().pointer, self.ui().dpi);
        let origin =
            |ui: &Ui<Self::Slot>, part| ui.rect_of(host.slot, host.item(part)).map(|r| [r.x, r.y]);
        match part {
            ScrollPart::Thumb(axis) => {
                if let Some(at) = origin(self.ui(), part) {
                    let grab = (along(axis, pointer) - along(axis, at)) / dpi;
                    self.send_scroll(host.slot, ScrollViewAction::ThumbPress { axis, grab });
                }
            }
            ScrollPart::Track(axis) => {
                if let Some(at) = origin(self.ui(), ScrollPart::Thumb(axis)) {
                    let dir = if along(axis, pointer) < along(axis, at) {
                        ScrollDir::Backward
                    } else {
                        ScrollDir::Forward
                    };
                    self.send_scroll(host.slot, ScrollViewAction::Page { axis, dir });
                }
            }
            ScrollPart::Viewport | ScrollPart::Content => {}
        }
        true
    }

    /// 押下中の `hit` がスクロールのつまみなら、ポインタ位置へ動かして `true`。
    fn drag_scroll(
        &mut self,
        hosts: &[ScrollHost<Self::Slot>],
        hit: Hit<Self::Slot>,
        pointer: [f32; 2],
    ) -> bool {
        let Some((host, part)) = ScrollHost::of(hosts, hit.slot, hit.item) else {
            return false;
        };
        if let ScrollPart::Thumb(axis) = part
            && let Some(r) = self
                .ui()
                .rect_of(host.slot, host.item(ScrollPart::Track(axis)))
        {
            let pos = (along(axis, pointer) - along(axis, [r.x, r.y])) / self.ui().dpi;
            self.send_scroll(host.slot, ScrollViewAction::ThumbDrag { axis, pos });
        }
        true
    }

    fn release_scrolls(&mut self, hosts: &[ScrollHost<Self::Slot>]) {
        for host in hosts {
            self.send_scroll(host.slot, ScrollViewAction::ThumbRelease);
        }
    }

    /// `Shift` の押下状態だけを持つ修飾キー。
    fn shift_modifiers(&self) -> Modifiers {
        Modifiers {
            shift: self.ui().shift,
            ..Modifiers::default()
        }
    }

    /// 行 (または開閉記号) の押下。行を持たない `hit` は何もしない。
    fn click_row(&mut self, hit: Hit<Self::Slot>) -> Followup {
        let modifiers = self.shift_modifiers();
        let Some(item) = hit.item.filter(|&item| item < VIRTUAL_SCROLL) else {
            return Followup::None;
        };
        let (Some(id), Some(rows)) = (
            row_of(item),
            self.widget_mut(hit.slot).and_then(Widget::rows),
        ) else {
            return Followup::None;
        };
        if is_disclosure(item) {
            rows.toggle(id)
        } else {
            rows.click(id, modifiers)
        }
    }

    /// フォーカス中のリストへキーを送る。消費しなければ `None`。
    fn key_rows(&mut self, slot: Self::Slot, input: &Input) -> Option<Followup> {
        let key = space_key(input)?;
        self.widget_mut(slot)?.rows()?.key(key)
    }

    fn reveal_rows(&mut self, slot: Self::Slot, scale: crate::tokens::Scale) {
        if let Some(rows) = self.widget_mut(slot).and_then(Widget::rows) {
            rows.reveal(scale);
        }
    }

    /// ドラッグ中のポインタが `slot` の上端・下端から 24 px 以内なら、一覧をスクロールする。
    fn edge_scroll_rows(&mut self, slot: Self::Slot, seconds: f32, max_speed: f32) {
        let ui = self.ui();
        let Some(rect) = ui.rect_of(slot, None) else {
            return;
        };
        let (y, dpi) = (ui.pointer[1], ui.dpi);
        let top = (y - rect.y) / dpi;
        let bottom = (rect.y + rect.height - y) / dpi;
        let speed = edge_scroll(top, max_speed) - edge_scroll(bottom, max_speed);
        self.send_scroll(
            slot,
            ScrollViewAction::Wheel {
                dx: 0.0,
                dy: speed * seconds,
            },
        );
    }

    /// 内部ドラッグ中、ポインタが一覧の上にあれば、端でその一覧をスクロールする。
    fn tick_row_drag(&mut self, seconds: f32, max_speed: f32) {
        if let Some(slot) = self.ui().hot.filter(|slot| slot.can(Capability::Virtual))
            && self.ui().drag.active()
        {
            self.edge_scroll_rows(slot, seconds, max_speed);
        }
    }

    /// OS のファイルがウィンドウの上に入った (`true`) か、出た (`false`)。ファイルを受ける全部品へ伝える。
    fn file_hover(&mut self, on: bool) {
        visit_drop_targets(self, |_, target| {
            if on && target.accepts(FILES) {
                target.drag_enter(FILES);
            } else {
                target.drag_leave();
            }
        });
    }

    /// OS のファイルが落とされた。受ける部品が受理したら `paths`、なければ空を返す。
    fn file_drop<'a>(&mut self, paths: &'a [PathBuf]) -> &'a [PathBuf] {
        let mut accepted = false;
        visit_drop_targets(self, |_, target| {
            accepted |= target.accepts(FILES);
            target.drop_in(FILES);
        });
        if accepted { paths } else { &[] }
    }

    /// 行 `hit` の押下で、種類 `kind` の内部ドラッグの候補を作る。行を持たない `hit` は何もしない。
    /// 開始は `advance_row_drag` が移動量で決める。
    fn begin_row_drag(&mut self, hit: Hit<Self::Slot>, kind: u32) {
        let Some(item) = hit.item.filter(|&item| item < VIRTUAL_SCROLL) else {
            return;
        };
        if self.widget_mut(hit.slot).and_then(Widget::rows).is_none() {
            return;
        }
        let ui = self.ui_mut();
        let (pointer, threshold) = (ui.pointer, DRAG_THRESHOLD * ui.dpi);
        ui.drag.begin(kind, item, pointer, threshold);
    }

    /// ポインタの移動を内部ドラッグへ伝える。ドラッグ中は、ポインタの下で荷を受ける部品だけを `drag_over` にする。
    fn advance_row_drag(&mut self) {
        let ui = self.ui_mut();
        let pointer = ui.pointer;
        let Some(kind) = ui.drag.moved(pointer) else {
            return;
        };
        let hot = ui.hot;
        visit_drop_targets(self, |slot, target| {
            if Some(slot) == hot && target.accepts(kind) {
                target.drag_enter(kind);
            } else {
                target.drag_leave();
            }
        });
    }

    /// 解放で内部ドラッグを終える。ドラッグとして離したときだけ落とし先を返し、荷を受ける部品の `drag_over` は全て解く。
    fn finish_row_drag(&mut self) -> Option<DragEnd<Self::Slot>> {
        let release = self.ui_mut().drag.finish()?;
        let end = match release {
            Release::Click => None,
            Release::Dropped(payload) => land_drag(self, payload),
        };
        visit_drop_targets(self, |_, target| target.drag_leave());
        end
    }

    /// 開閉の状態を、層へ反映する。新しく開いた面は最前面へ置く。
    fn sync_layers(&mut self) {
        let slots = self.ui().layers.slots().to_vec();
        let states: Vec<(u32, bool)> = slots
            .into_iter()
            .filter_map(|slot| {
                let id = self.ui().layers.id_of(slot)?;
                Some((id, self.surface_mut(slot).is_some_and(|s| s.is_open())))
            })
            .collect();
        self.ui_mut().layers.host.sync(states);
    }

    /// `hit` が属する層。トリガー自身も含める (押下で開閉を切り替えるため)。
    fn layer_of(&mut self, hit: Hit<Self::Slot>) -> Option<u32> {
        let id = self.ui().layers.id_of(hit.slot)?;
        self.surface_mut(hit.slot)
            .filter(|surface| surface.owns(hit.item))
            .map(|_| id)
    }

    fn close_surface(&mut self, slot: Self::Slot) {
        if let Some(surface) = self.surface_mut(slot) {
            surface.close();
        }
    }

    /// 外側の押下で、重なりの規則が閉じた層の面を閉じる。
    fn dismiss_outside(&mut self, hit: Option<Hit<Self::Slot>>) {
        let inside = hit.and_then(|hit| self.layer_of(hit));
        let closed = self.ui_mut().layers.host.dismiss_outside(inside);
        for id in closed {
            if let Some(slot) = self.ui().layers.slot_of(id) {
                self.close_surface(slot);
            }
        }
    }

    /// メニューの操作の後始末。実行された項目のラベルを控え、層を同期する。
    fn after_menu(&mut self) {
        let slots = self.ui().layers.slots().to_vec();
        let label = slots
            .into_iter()
            .find_map(|slot| self.surface_mut(slot).and_then(MenuSurface::take_label));
        if let Some(label) = label {
            self.ui_mut().layers.log = label;
        }
        self.sync_layers();
    }

    /// 開いているメニュー、またはキー操作中の面へキーを送る。消費したら `true`。
    fn menu_key(&mut self, input: &Input) -> bool {
        let key = match input {
            Input::Key { key, .. } => *key,
            Input::Text(text) => match (text.chars().next(), text.chars().count()) {
                (Some(c), 1) => Key::Character(c.to_ascii_lowercase()),
                _ => return false,
            },
            _ => return false,
        };
        let layers = &self.ui().layers;
        let front = layers.host.frontmost().and_then(|id| layers.slot_of(id));
        let keyboard = layers.keyboard().filter(|_| layers.armed);
        let Some(slot) = front.or(keyboard) else {
            return false;
        };
        if let Some(surface) = self.surface_mut(slot) {
            surface.key(key);
        }
        let closed = !self.surface_mut(slot).is_some_and(|s| s.is_open());
        if self.ui().layers.keyboard() == Some(slot) && closed && key == Key::Escape {
            self.ui_mut().layers.armed = false;
            if let Some(surface) = self.surface_mut(slot) {
                surface.release_key();
            }
        }
        self.after_menu();
        true
    }

    /// メニューの面の項目へのホバー。引き金の項目は面へ伝える。
    fn hover_menus(&mut self, hit: Option<Hit<Self::Slot>>) {
        let Some(Hit {
            slot,
            item: Some(item),
            ..
        }) = hit
        else {
            return;
        };
        if let Some(surface) = self.surface_mut(slot) {
            match popup_item(Some(item)) {
                Some((level, index)) => surface.hover(level, index),
                None => surface.hover_trigger(item),
            }
        }
    }

    fn activate_menu(&mut self, hit: Hit<Self::Slot>) {
        if let Some(surface) = self.surface_mut(hit.slot) {
            match popup_item(hit.item) {
                Some((level, index)) => surface.activate(level, index),
                None => surface.press_trigger(hit.item),
            }
        }
        self.after_menu();
    }

    /// 副ボタンの押下。外側を閉じ、ポインタの位置で開く面があれば開く。
    fn press_secondary(&mut self, hit: Option<Hit<Self::Slot>>) {
        self.dismiss_outside(hit);
        if let Some(hit) = hit.filter(|hit| hit.item.is_none()) {
            let ui = self.ui();
            let at = [ui.pointer[0] / ui.dpi, ui.pointer[1] / ui.dpi];
            if let Some(surface) = self.surface_mut(hit.slot) {
                surface.open_at(at);
            }
        }
        self.sync_layers();
    }

    /// 全ての層の面を閉じ、キー操作を解除する。
    fn close_layers(&mut self) {
        for slot in self.ui().layers.slots().to_vec() {
            self.close_surface(slot);
        }
        self.ui_mut().layers.reset();
    }

    /// キー操作で受ける面へ、キーを送り始める。
    fn arm_keyboard(&mut self) {
        let Some(slot) = self.ui().layers.keyboard() else {
            return;
        };
        self.ui_mut().layers.armed = true;
        if let Some(surface) = self.surface_mut(slot) {
            surface.focus_first();
        }
    }

    /// フォーカス中の選択グループへ roving focus のキーを送る。消費したら `true`。
    fn group_key(&mut self, focus: Option<Self::Slot>, input: &Input) -> bool {
        let Some(key) = space_key(input) else {
            return false;
        };
        if !matches!(
            key,
            Key::ArrowLeft
                | Key::ArrowRight
                | Key::Home
                | Key::End
                | Key::Enter
                | Key::Character(' ')
        ) {
            return false;
        }
        let Some(group) = focus.and_then(|slot| self.group_mut(slot)) else {
            return false;
        };
        group.send(ActionGroupAction::Key(key));
        true
    }
}

/// 種類の列挙 `$slot` と、`$app` の表を 1 か所の宣言から作る。
/// 各種類は `名前 => 状態のフィールド [性質, ...]`。フィールドを持たない種類は `=> ...` を、性質を持たない種類は `[...]` を省く。
/// 宣言順が `SlotKey::ALL` の順になる。`menus` には、欄とは別の状態が持つ候補のメニューを、
/// `scrolls` には、スクロール部品の持ち主を並べる。
#[macro_export]
macro_rules! widget_slots {
    (
        $app:ty, $ui:ident, $vis:vis enum $slot:ident {
            $($variant:ident $(=> $($path:ident).+)? $([$($cap:ident),* $(,)?])?),+ $(,)?
        }
        $(menus { $($menu:ident => $($menu_path:ident).+),+ $(,)? })?
        $(scrolls [$($scroll:expr),+ $(,)?])?
    ) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        $vis enum $slot {
            $($variant),+
        }

        impl $crate::widget::SlotKey for $slot {
            const ALL: &'static [Self] = &[$($slot::$variant),+];

            fn capabilities(self) -> &'static [$crate::widget::Capability] {
                match self {
                    $($slot::$variant => &[$($($crate::widget::Capability::$cap),*)?],)+
                }
            }
        }

        impl $crate::widget::Widgets for $app {
            type Slot = $slot;

            fn ui(&self) -> &$crate::host::Ui<$slot> {
                &self.$ui
            }

            fn ui_mut(&mut self) -> &mut $crate::host::Ui<$slot> {
                &mut self.$ui
            }

            fn widget(&self, slot: $slot) -> Option<&dyn $crate::widget::Widget> {
                let widget: &dyn $crate::widget::Widget = match slot {
                    $($($slot::$variant => &self.$($path).+,)?)+
                    _ => return None,
                };
                Some(widget)
            }

            fn widget_mut(&mut self, slot: $slot) -> Option<&mut dyn $crate::widget::Widget> {
                let widget: &mut dyn $crate::widget::Widget = match slot {
                    $($($slot::$variant => &mut self.$($path).+,)?)+
                    _ => return None,
                };
                Some(widget)
            }

            $(
                fn menu_mut(
                    &mut self,
                    slot: $slot,
                ) -> Option<&mut dyn $crate::pointer::MenuSurface> {
                    let menu: &mut dyn $crate::pointer::MenuSurface = match slot {
                        $($slot::$menu => &mut self.$($menu_path).+,)+
                        _ => return None,
                    };
                    Some(menu)
                }
            )?

            $(
                fn scroll_hosts(&self) -> &'static [$crate::widget::ScrollHost<$slot>] {
                    const HOSTS: &[$crate::widget::ScrollHost<$slot>] = &[$($scroll),+];
                    HOSTS
                }
            )?
        }
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::host::MenuLayers;

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum Probe {
        A,
        B,
        C,
    }

    impl SlotKey for Probe {
        const ALL: &'static [Self] = &[Self::A, Self::B, Self::C];

        fn capabilities(self) -> &'static [Capability] {
            &[]
        }
    }

    #[test]
    fn widget_id_round_trips_slot_and_item() {
        let id = WidgetId::new(Probe::B, Some(7));
        assert_eq!(id.slot::<Probe>(), Some(Probe::B));
        assert_eq!(id.item(), Some(7));
        assert_eq!(WidgetId::new(Probe::A, None).item(), None);
        assert!(WidgetId::from_tag(5).is_none());
    }

    #[test]
    fn tabs_items_are_list_children_unless_quiet() {
        let strip = || View::column().with(View::row().with(View::boxed()).with(View::boxed()));
        let mut view = strip();
        assert_eq!(
            TabsState::new()
                .item_children(&mut view)
                .map(|items| items.len()),
            Some(2)
        );
        let quiet = TabsState {
            quiet: true,
            ..TabsState::new()
        };
        let mut view = strip();
        assert_eq!(
            quiet.item_children(&mut view).map(|items| items.len()),
            Some(1)
        );
    }

    struct ProbeApp {
        ui: Ui<Probe>,
        tabs: TabsState,
        button: ButtonState,
        group: ActionGroupState,
    }

    impl Widgets for ProbeApp {
        type Slot = Probe;

        fn ui(&self) -> &Ui<Probe> {
            &self.ui
        }

        fn ui_mut(&mut self) -> &mut Ui<Probe> {
            &mut self.ui
        }

        fn widget(&self, slot: Probe) -> Option<&dyn Widget> {
            let widget: &dyn Widget = match slot {
                Probe::A => &self.tabs,
                Probe::B => &self.button,
                Probe::C => &self.group,
            };
            Some(widget)
        }

        fn widget_mut(&mut self, slot: Probe) -> Option<&mut dyn Widget> {
            let widget: &mut dyn Widget = match slot {
                Probe::A => &mut self.tabs,
                Probe::B => &mut self.button,
                Probe::C => &mut self.group,
            };
            Some(widget)
        }
    }

    #[test]
    fn items_follow_the_widget_not_a_declaration() {
        let mut app = ProbeApp {
            ui: Ui::new(MenuLayers::declared()),
            tabs: TabsState::new(),
            button: ButtonState::new("Button"),
            group: ActionGroupState::action_button_group(),
        };
        assert!(app.has_items(Probe::A));
        assert!(!app.has_items(Probe::B));
        assert!(app.has_items(Probe::C));
    }

    #[test]
    fn focus_is_held_by_groups_only() {
        let app = ProbeApp {
            ui: Ui::new(MenuLayers::declared()),
            tabs: TabsState::new(),
            button: ButtonState::new("Button"),
            group: ActionGroupState::action_button_group(),
        };
        assert!(!app.holds_focus(Probe::A));
        assert!(!app.takes_focus(Probe::B));
        assert!(app.holds_focus(Probe::C));
    }

    #[test]
    fn scroll_host_finds_part_by_item() {
        let hosts = [
            ScrollHost::page(Probe::A),
            ScrollHost::offset(Probe::B, 100),
        ];
        let part = ScrollPart::Thumb(ScrollAxis::Vertical);
        assert_eq!(
            ScrollHost::of(&hosts, Probe::B, hosts[1].item(part)),
            Some((hosts[1], part))
        );
        assert_eq!(ScrollHost::of(&hosts, Probe::A, Some(99)), None);
    }
}
