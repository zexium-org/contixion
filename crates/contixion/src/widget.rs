//! スロット (ホストが並べる部品の種類) からウィジェットを引く表と、表を介した共通の操作。

use std::fmt::Debug;

use contixion_core::Reducer;
use contixion_input::{Input, Key, TextInputAction, TextInputState};

use crate::pointer::{Activatable, Draggable, ItemInteractive, MenuSurface, Ordinal, SidePress};
use crate::text_edit::TextEdit;
use crate::widgets::host::Target;
use crate::widgets::{
    AccordionState, BreadcrumbsState, CardState, CheckboxState, CloseButtonState, ColorAreaState,
    ColorFieldState, ColorSliderState, ColorWheelState, DialogState, MeterState, NumberFieldState,
    OverlayState, PopoverState, ProgressBarState, ProgressCircleState, RadioState, SearchState,
    SidenavState, SplitViewState, SwatchState, SwitchState, TabsState, TextFieldState, ToastState,
    TooltipState, TopNavState, TrayState,
};
use crate::widgets::{
    ActionBar, ActionBarAction, ActionBarState, ActionButton, ActionButtonAction,
    ActionButtonState, ActionGroup, ActionGroupAction, ActionGroupState, ActionMenu,
    ActionMenuAction, ActionMenuState, Button, ButtonAction, ButtonGroup, ButtonGroupAction,
    ButtonGroupState, ButtonState, CloseButtonAction, Combobox, ComboboxAction, ComboboxState,
    ContextMenu, ContextMenuAction, ContextMenuState, Dropzone, DropzoneAction, DropzoneState,
    Interactive, LevelMeter, LevelMeterAction, LevelMeterState, Link, LinkAction, LinkState,
    ListView, ListViewAction, ListViewState, Menu, MenuAction, MenuBar, MenuBarAction,
    MenuBarState, MenuState, Picker, PickerAction, PickerState, RangeSlider, RangeSliderAction,
    RangeSliderState, ScrollAxis, ScrollPart, ScrollView, ScrollViewAction, ScrollViewState,
    Slider, SliderAction, SliderState, SwatchGroup, SwatchGroupAction, SwatchGroupState, Table,
    TableAction, TableState, TreeView, TreeViewAction, TreeViewState,
};

/// スロットの性質。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Capability {
    /// IME を有効にする文字入力欄。
    Ime,
    /// 文字入力欄。
    Text,
    /// roving focus を持つ選択グループ。
    Group,
    /// キー操作のためフォーカスを持つ仮想化リスト。
    List,
    /// 仮想化された行を持つウィジェット。
    Virtual,
    /// 閉じた状態で寸法を持たないため、カード全体を操作対象にする。
    Card,
    /// 押下から解放まで、ポインタ位置で値を決める。
    Drag,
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

    /// 押下でフォーカスを得る種類。
    #[must_use]
    fn takes_focus(self) -> bool {
        self.can(Capability::Text) || self.can(Capability::Group) || self.can(Capability::List)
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
pub const fn demo_item(part: ScrollPart) -> usize {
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

    #[must_use]
    pub const fn offset(slot: S, base: usize) -> Self {
        Self {
            slot,
            base: Some(base),
        }
    }

    /// `part` の `WidgetId` の項目。
    #[must_use]
    pub const fn item(self, part: ScrollPart) -> Option<usize> {
        match self.base {
            None => scroll_item(part),
            Some(base) => Some(base + demo_item(part)),
        }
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
}

impl Dropdown for PickerState {
    fn is_open(&self) -> bool {
        self.open
    }

    fn toggle(&mut self) {
        let _ = Picker.reduce(self, PickerAction::ToggleOpen);
    }
}

impl Dropdown for ComboboxState {
    fn is_open(&self) -> bool {
        self.open
    }

    fn toggle(&mut self) {
        let _ = Combobox.reduce(self, ComboboxAction::ToggleOpen);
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
    fn group(&mut self) -> Option<&mut ActionGroupState> {
        None
    }
    /// ポインタが乗った (`true`) か、外れた (`false`)。
    fn hover(&mut self, _on: bool) {}
    /// 押下中 (`true`) か、解放した (`false`)。`item` は押した項目。
    fn hold(&mut self, _item: Option<usize>, _on: bool) {}
    /// 項目単位のホバー。`None` は解除。
    fn hover_item(&mut self, _item: Option<usize>) {}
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
    ButtonState { interactive, hover, hold_active }
    ActionButtonState { interactive, hover, hold_active }
    LinkState { interactive, hover, hold_active }
    CardState { interactive, activatable, hover, hold_active }
    CloseButtonState { interactive, activatable, hover, hold_active }
    SliderState { interactive, hover, hold_active }
    SearchState { interactive, hover, hold_active, text_edit, side_press }
    ScrollViewState { interactive, hover }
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
    ProgressBarState { draggable }
    ProgressCircleState { draggable }
    MeterState { draggable }
    MenuState { ordinal, menu_surface }
    AccordionState { ordinal, item_interactive }
    BreadcrumbsState { ordinal, item_interactive }
    SidenavState { ordinal, item_interactive }
    TableState { ordinal }
    TabsState { ordinal }
    TopNavState { ordinal }
    ContextMenuState { menu_surface }
    ActionMenuState { menu_surface }
    MenuBarState { menu_surface }
}

impl Widget for RangeSliderState {
    fn interactive(&mut self) -> Option<&mut dyn Interactive> {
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
    fn group(&mut self) -> Option<&mut ActionGroupState> {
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
    fn hover_item(&mut self, item: Option<usize>) {
        for index in 0..self.items.len() {
            let action = ButtonAction::SetHovered(item == Some(index));
            self.send(ButtonGroupAction::Item { index, action });
        }
    }
}

impl Widget for ActionBarState {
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

/// `chain` を先頭から順に試し、入力を消費した最初のもので止める。
pub fn first_consumed<T>(
    host: &mut T,
    input: &Input,
    chain: &[fn(&mut T, &Input) -> bool],
) -> bool {
    chain.iter().any(|handler| handler(host, input))
}

/// 種類から状態を引く表。`widget_table!` が作る。表の上の共通操作を既定で持つ。
pub trait Widgets {
    type Slot: SlotKey;

    fn widget(&self, slot: Self::Slot) -> Option<&dyn Widget>;

    fn widget_mut(&mut self, slot: Self::Slot) -> Option<&mut dyn Widget>;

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

    fn text_edit(&self, slot: Self::Slot) -> Option<&dyn TextEdit> {
        self.widget(slot)?.text_edit()
    }

    fn text_edit_mut(&mut self, slot: Self::Slot) -> Option<&mut dyn TextEdit> {
        self.widget_mut(slot)?.text_edit_mut()
    }

    fn group_mut(&mut self, slot: Self::Slot) -> Option<&mut ActionGroupState> {
        self.widget_mut(slot)?.group()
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

/// `$app` の種類 `$slot` から、状態のフィールドを引く `Widgets` を実装する。
/// `menus` には、欄とは別の状態が持つ候補のメニューを並べる。
#[macro_export]
macro_rules! widget_table {
    (
        $app:ty, $slot:ident {
            $($variant:ident => $($path:ident).+),+ $(,)?
        }
        $(menus { $($menu:ident => $($menu_path:ident).+),+ $(,)? })?
    ) => {
        impl $crate::widget::Widgets for $app {
            type Slot = $slot;

            fn widget(&self, slot: $slot) -> Option<&dyn $crate::widget::Widget> {
                let widget: &dyn $crate::widget::Widget = match slot {
                    $($slot::$variant => &self.$($path).+,)+
                    _ => return None,
                };
                Some(widget)
            }

            fn widget_mut(&mut self, slot: $slot) -> Option<&mut dyn $crate::widget::Widget> {
                let widget: &mut dyn $crate::widget::Widget = match slot {
                    $($slot::$variant => &mut self.$($path).+,)+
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
        }
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum Probe {
        A,
        B,
    }

    impl SlotKey for Probe {
        const ALL: &'static [Self] = &[Self::A, Self::B];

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
