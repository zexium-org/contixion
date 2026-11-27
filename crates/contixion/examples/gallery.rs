//! 全 42 ウィジェットを一覧・操作できるギャラリー例。
//! `cargo run -p contixion --example gallery --features gpu,platform`

use contixion::app::{Clock, Drawn, Gfx, Page, Typesetter, settle, window_tree};
use contixion::core::Reducer;
use contixion::layout::{Layout, LayoutRect, Tree};
use contixion::num::{f32_usize, f64_f32, u32_f32, usize_f32};
use contixion::overlay::OverlayHost;
use contixion::platform::accesskit::{ActionRequest, TreeUpdate};
use contixion::platform::blink::caret_visible;
use contixion::platform::{
    Handler, ImeEvent, Input, Key, PointerButton, SystemClipboard, TextInputAction, TextInputState,
    Waker, Window, WindowConfig, action_for, clipboard_command, run, run_command,
};
use contixion::text::{FontSystem, Scene, TextStyle};
use contixion::text_edit::{AreaLines, EditScroll, TextEdit, ime_area};
use contixion::tokens::{Scale, Theme};
use contixion::virtual_list::{Release, RowDrag, VirtualScroll, flatten_tree, reorder};
use contixion::widgets::host::{DRAG_THRESHOLD, PointerCapture, Target, edge_scroll, hit_test};
use contixion::widgets::view::{self, Built, Measure};
use contixion::widgets::{
    Accordion, AccordionAction, AccordionItem, AccordionState, ActionBar, ActionBarAction,
    ActionBarState, ActionButton, ActionButtonAction, ActionButtonState, ActionGroup,
    ActionGroupAction, ActionGroupState, ActionMenu, ActionMenuAction, ActionMenuState,
    AvatarState, BadgeState, BreadcrumbItem, Breadcrumbs, BreadcrumbsAction, BreadcrumbsState,
    Button, ButtonAction, ButtonGroup, ButtonGroupAction, ButtonGroupState, ButtonState, Card,
    CardAction, CardState, Checkbox, CheckboxAction, CheckboxState, CloseButton, CloseButtonAction,
    CloseButtonState, ColorArea, ColorAreaAction, ColorAreaState, ColorFieldState, ColorSlider,
    ColorSliderAction, ColorSliderState, ColorWheel, ColorWheelAction, ColorWheelState, Combobox,
    ComboboxAction, ComboboxState, ContextMenu, ContextMenuAction, ContextMenuState, Dialog,
    DialogAction, DialogState, DividerState, Dropzone, DropzoneAction, DropzoneState, FILES,
    FieldLabelState, FocusMove, HelpTextState, IconName, IconState, LevelMeter, LevelMeterAction,
    LevelMeterState, Link, LinkAction, LinkState, ListView, ListViewAction, ListViewPart,
    ListViewState, Menu, MenuAction, MenuBar, MenuBarAction, MenuBarState, MenuItemData, MenuPart,
    MenuSite, MenuState, Meter, MeterAction, MeterState, Modifiers, NumberField, NumberFieldAction,
    NumberFieldState, Overlay, OverlayAction, OverlayState, Picker, PickerAction, PickerState,
    Popover, PopoverAction, PopoverPlacement, PopoverState, ProgressBar, ProgressBarAction,
    ProgressBarState, ProgressCircle, ProgressCircleAction, ProgressCircleState, Radio,
    RadioAction, RadioState, RangeSlider, RangeSliderAction, RangeSliderState, ScrollAxes,
    ScrollAxis, ScrollBarState, ScrollDir, ScrollPart, ScrollView, ScrollViewAction,
    ScrollViewState, Search, SearchAction, SearchState, SelectionMode, Sidenav, SidenavAction,
    SidenavItem, SidenavState, Size, Slider, SliderAction, SliderState, SplitView, SplitViewAction,
    SplitViewState, StatusLightState, Swatch, SwatchAction, SwatchGroup, SwatchGroupAction,
    SwatchGroupItem, SwatchGroupState, SwatchState, Switch, SwitchAction, SwitchState, TabItem,
    Table, TableAction, TablePart, TableState, Tabs, TabsAction, TabsState, TextFieldState, Toast,
    ToastAction, ToastState, Tooltip, TooltipAction, TooltipState, TopNav, TopNavAction,
    TopNavItem, TopNavState, Tray, TrayAction, TrayState, TreeView, TreeViewAction, TreeViewPart,
    TreeViewState, View,
};
use contixion::widgets::{Interactive, Palette};
use std::collections::HashMap;
use std::f32::consts::TAU;
use std::path::PathBuf;
use std::time::{Duration, Instant};
use unicode_segmentation::UnicodeSegmentation;

const HEADER_H: f32 = 60.0;
const FOOTER_H: f32 = 40.0;
/// メニューの面の項目の `WidgetId` の項目 は `POPUP + 階層 × 100 + 添字`。
const POPUP: usize = 1000;

/// 見本の `Table` の全高 (論理 px)。
const TABLE_HEIGHT: f32 = 200.0;
const LAYER_CONTEXT: u32 = 1;
const LAYER_ACTION: u32 = 2;
const LAYER_BAR: u32 = 3;
const PICKER_OPTIONS: [&str; 3] = ["Option 1", "Option 2", "Option 3"];
/// 内部ドラッグで `ListView` の行を運ぶ種類。
const ROW_KIND: u32 = 1;
/// 端スクロールの最大速度 (論理 px / 秒)。
const EDGE_SPEED_MAX: f32 = 900.0;
/// `LevelMeter` を進める間隔。
const LEVEL_FRAME: Duration = Duration::from_millis(16);
/// ポインタが乗ったとき、ホバー状態を受け取るウィジェット。
const HOVERABLE: [Slot; 17] = [
    Slot::ScrollView,
    Slot::Button,
    Slot::ActionButton,
    Slot::Link,
    Slot::Card,
    Slot::CloseButton,
    Slot::TextField,
    Slot::TextArea,
    Slot::Checkbox,
    Slot::Radio,
    Slot::Switch,
    Slot::Slider,
    Slot::RangeSlider,
    Slot::NumberField,
    Slot::Search,
    Slot::Picker,
    Slot::Combobox,
];

/// `(スロット, 見出し, 説明, view)` の一覧を、`状態 => (説明の書式)` の宣言から作る。
/// `@view 式` は、`状態.view(テーマ, スケール)` 以外で view を作る項目。
macro_rules! catalog {
    ($app:ident; $($rest:tt)*) => {{
        let mut items: Vec<StageItem> = Vec::new();
        catalog!(@push $app, items; $($rest)*);
        items
    }};
    (@push $app:ident, $items:ident;) => {};
    (@push $app:ident, $items:ident; $slot:ident, $role:literal, @view $view:expr => ($($info:tt)*); $($rest:tt)*) => {
        $items.push((Slot::$slot, $role, format!($($info)*), $view));
        catalog!(@push $app, $items; $($rest)*);
    };
    (@push $app:ident, $items:ident; $slot:ident, $role:literal, $state:expr => ($($info:tt)*); $($rest:tt)*) => {
        $items.push((Slot::$slot, $role, format!($($info)*), $state.view($app.theme, $app.scale)));
        catalog!(@push $app, $items; $($rest)*);
    };
}

macro_rules! send {
    ($reducer:expr, $state:expr, $action:expr) => {{
        let _ = $reducer.reduce(&mut $state, $action);
    }};
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Stage {
    W1,
    W2,
    W3,
    W4,
    W5,
    M1,
    M3,
    M4,
    M5,
}

impl Stage {
    const fn next(self) -> Self {
        match self {
            Self::W1 => Self::W2,
            Self::W2 => Self::W3,
            Self::W3 => Self::W4,
            Self::W4 => Self::W5,
            Self::W5 => Self::M1,
            Self::M1 => Self::M3,
            Self::M3 => Self::M4,
            Self::M4 => Self::M5,
            Self::M5 => Self::W1,
        }
    }

    const fn prev(self) -> Self {
        match self {
            Self::W1 => Self::M5,
            Self::M5 => Self::M4,
            Self::M4 => Self::M3,
            Self::W2 => Self::W1,
            Self::M3 => Self::M1,
            Self::W3 => Self::W2,
            Self::W4 => Self::W3,
            Self::W5 => Self::W4,
            Self::M1 => Self::W5,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Slot {
    Button,
    ActionButton,
    Icon,
    Divider,
    Link,
    StatusLight,
    Badge,
    ProgressBar,
    ProgressCircle,
    TextField,
    TextArea,
    Checkbox,
    Radio,
    Switch,
    Slider,
    NumberField,
    Search,
    FieldLabel,
    HelpText,
    Overlay,
    Popover,
    Tooltip,
    Menu,
    Picker,
    Combobox,
    Dialog,
    Toast,
    Tray,
    Accordion,
    Avatar,
    Breadcrumbs,
    Card,
    Sidenav,
    SplitView,
    Table,
    Tabs,
    TopNav,
    ColorArea,
    ColorSlider,
    ColorWheel,
    ColorField,
    Swatch,
    SwatchGroup,
    Scroll,
    ScrollBar,
    ScrollView,
    ActionGroup,
    ToggleButtonGroup,
    ActionButtonGroup,
    ButtonGroup,
    ActionBar,
    CloseButton,
    ContextMenu,
    ActionMenu,
    MenuBar,
    ListView,
    TreeView,
    VirtualTable,
    RangeSlider,
    Meter,
    LevelMeter,
    Dropzone,
}

impl Slot {
    /// 宣言順の全スロット。`tag` の上位 8 bit はこの添字 + 1。
    const ALL: [Self; 62] = [
        Self::Button,
        Self::ActionButton,
        Self::Icon,
        Self::Divider,
        Self::Link,
        Self::StatusLight,
        Self::Badge,
        Self::ProgressBar,
        Self::ProgressCircle,
        Self::TextField,
        Self::TextArea,
        Self::Checkbox,
        Self::Radio,
        Self::Switch,
        Self::Slider,
        Self::NumberField,
        Self::Search,
        Self::FieldLabel,
        Self::HelpText,
        Self::Overlay,
        Self::Popover,
        Self::Tooltip,
        Self::Menu,
        Self::Picker,
        Self::Combobox,
        Self::Dialog,
        Self::Toast,
        Self::Tray,
        Self::Accordion,
        Self::Avatar,
        Self::Breadcrumbs,
        Self::Card,
        Self::Sidenav,
        Self::SplitView,
        Self::Table,
        Self::Tabs,
        Self::TopNav,
        Self::ColorArea,
        Self::ColorSlider,
        Self::ColorWheel,
        Self::ColorField,
        Self::Swatch,
        Self::SwatchGroup,
        Self::Scroll,
        Self::ScrollBar,
        Self::ScrollView,
        Self::ActionGroup,
        Self::ToggleButtonGroup,
        Self::ActionButtonGroup,
        Self::ButtonGroup,
        Self::ActionBar,
        Self::CloseButton,
        Self::ContextMenu,
        Self::ActionMenu,
        Self::MenuBar,
        Self::ListView,
        Self::TreeView,
        Self::VirtualTable,
        Self::RangeSlider,
        Self::Meter,
        Self::LevelMeter,
        Self::Dropzone,
    ];

    /// ウィジェットが宣言する性質。IME は文字入力欄のうち、数値・色コード (ASCII のみ) を除く。
    const fn capabilities(self) -> &'static [Capability] {
        use Capability::{Card, Group, Ime, List, Text, Virtual};
        match self {
            Self::TextField | Self::TextArea | Self::Search | Self::Combobox => &[Text, Ime],
            Self::NumberField | Self::ColorField => &[Text],
            Self::ActionGroup | Self::ToggleButtonGroup | Self::ActionButtonGroup => &[Group],
            Self::ListView | Self::TreeView => &[List, Virtual],
            Self::VirtualTable => &[Virtual],
            Self::Overlay
            | Self::Popover
            | Self::Tooltip
            | Self::Dialog
            | Self::Toast
            | Self::Tray => &[Card],
            _ => &[],
        }
    }

    fn can(self, capability: Capability) -> bool {
        self.capabilities().contains(&capability)
    }
}

/// `Slot::capabilities` の要素。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Capability {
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
}

/// ヒット対象の識別子。`View::target` の `tag` に符号化される。
/// スロットの序数 + 1 を上位 8 bit、項目の序数 + 1 を下位 24 bit に持ち、項目部 0 はウィジェット全体を指す。
/// 項目が `None` のとき、`Capability::Card` のウィジェットはカード全体、他はウィジェット全体を指す。
/// 上位 8 bit が 0 の `tag` はウィジェット内部の部位 (`*Part as u32`) であり、ホストの対象ではない。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct WidgetId(u32);

impl WidgetId {
    /// 項目部の最大値 (24 bit)。
    const ITEM_MAX: u32 = 0x00FF_FFFF;

    fn new(slot: Slot, item: Option<usize>) -> Self {
        let item = item.map_or(0, |i| {
            u32::try_from(i + 1).map_or(Self::ITEM_MAX, |n| n.min(Self::ITEM_MAX))
        });
        Self(((slot as u32 + 1) << 24) | item)
    }

    /// `tag` がホストの対象なら、その識別子。
    const fn from_tag(tag: u32) -> Option<Self> {
        if tag >> 24 == 0 {
            None
        } else {
            Some(Self(tag))
        }
    }

    const fn tag(self) -> u32 {
        self.0
    }

    fn slot(self) -> Option<Slot> {
        let ordinal = usize::try_from((self.0 >> 24).checked_sub(1)?).ok()?;
        Slot::ALL.get(ordinal).copied()
    }

    fn item(self) -> Option<usize> {
        (self.0 & Self::ITEM_MAX)
            .checked_sub(1)
            .and_then(|n| usize::try_from(n).ok())
    }
}

/// `View::target` へ渡す `tag`。
fn tag(slot: Slot, item: Option<usize>) -> u32 {
    WidgetId::new(slot, item).tag()
}

/// 仮想化リストの `WidgetId` の項目 の区分。行は添字または id、開閉記号は `DISCLOSURE + id`、
/// `ScrollView` の部位は `VIRTUAL_SCROLL + demo_item`。
const DISCLOSURE: usize = 1 << 21;
const VIRTUAL_SCROLL: usize = 1 << 22;

/// `Breadcrumbs` の子 (項目と区切りの交互) の `ordinal` が指す項目。区切りは `None`。
const fn crumb_index(ordinal: usize) -> Option<usize> {
    let item = ordinal / 2;
    if ordinal == item * 2 {
        Some(item)
    } else {
        None
    }
}

/// `TreeView` の項目番号が属する行の id。スクロール部品は `None`。
fn tree_row(item: usize) -> Option<u64> {
    if item >= VIRTUAL_SCROLL {
        return None;
    }
    u64::try_from(item.checked_sub(DISCLOSURE).unwrap_or(item)).ok()
}
const VIRTUAL_ROWS: usize = 100_000;
const TABLE_ROWS: usize = 10_000;
const VIRTUAL_SIZE: [f32; 2] = [320.0, 240.0];
/// 見本の木の節点数。id `i` の子は `4i + 1..=4i + 4` (節点数未満)。
const TREE_NODES: u64 = 100_000;

fn virtual_scroll_tag(slot: Slot, part: ScrollPart) -> u32 {
    tag(slot, Some(VIRTUAL_SCROLL + demo_item(part)))
}

/// `ScrollView` の部位の `WidgetId` の項目。窓は `None`。
const fn scroll_item(part: ScrollPart) -> Option<usize> {
    match part {
        ScrollPart::Viewport => None,
        ScrollPart::Content => Some(0),
        ScrollPart::Track(ScrollAxis::Vertical) => Some(1),
        ScrollPart::Thumb(ScrollAxis::Vertical) => Some(2),
        ScrollPart::Track(ScrollAxis::Horizontal) => Some(3),
        ScrollPart::Thumb(ScrollAxis::Horizontal) => Some(4),
    }
}

/// 見本の `ScrollView` の部位の `WidgetId` の項目。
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

fn demo_tag(part: ScrollPart) -> u32 {
    tag(Slot::ScrollView, Some(demo_item(part)))
}

const SCROLL_PARTS: [ScrollPart; 6] = [
    ScrollPart::Viewport,
    ScrollPart::Content,
    ScrollPart::Track(ScrollAxis::Vertical),
    ScrollPart::Thumb(ScrollAxis::Vertical),
    ScrollPart::Track(ScrollAxis::Horizontal),
    ScrollPart::Thumb(ScrollAxis::Horizontal),
];

/// メニューの面の部位の `tag`。`ScrollView` の部位はこの画面では現れない。
fn menu_tag(slot: Slot, part: MenuPart) -> u32 {
    match part {
        MenuPart::Item { level, index } => tag(slot, Some(POPUP + level * 100 + index)),
        MenuPart::Scroll(part) => tag(slot, Some(POPUP * 10 + scroll_item(part).unwrap_or(0))),
    }
}

/// 実行された項目のラベルを取り出す。
fn take_label(menu: &mut MenuState) -> Option<String> {
    let path = menu.take_activated()?;
    Some(
        menu.item(&path)
            .map_or_else(String::new, |item| item.label.clone()),
    )
}

fn sample_context_menu() -> ContextMenuState {
    ContextMenuState {
        menu: sample_menu_items(),
        ..ContextMenuState::new()
    }
}

fn sample_action_menu() -> ActionMenuState {
    ActionMenuState {
        menu: sample_menu_items(),
        ..ActionMenuState::new()
    }
}

fn sample_menu_bar() -> MenuBarState {
    MenuBarState::new()
        .with_menu("File", sample_menu_items())
        .with_menu("Edit", sample_menu_items())
}

fn sample_big_cells() -> Vec<Vec<String>> {
    (0..TABLE_ROWS)
        .map(|row| vec![format!("Item {row}"), (row * 7 % 1000).to_string()])
        .collect()
}

fn sample_menu_items() -> MenuState {
    let mut menu = MenuState::new();
    menu.items = vec![
        MenuItemData::new("Cut")
            .with_icon(IconName::Cut)
            .with_shortcut("Ctrl+X"),
        MenuItemData::new("Copy")
            .with_icon(IconName::Copy)
            .with_shortcut("Ctrl+C"),
        MenuItemData::new("Paste")
            .with_icon(IconName::Paste)
            .with_shortcut("Ctrl+V"),
        MenuItemData::divider(),
        MenuItemData::new("Wrap").with_checked(true),
        MenuItemData::new("Disabled").with_disabled(true),
        MenuItemData::submenu(
            "More",
            vec![
                MenuItemData::new("Alpha"),
                MenuItemData::submenu("Beta", vec![MenuItemData::new("Deep")]),
            ],
        ),
    ];
    menu
}

fn scroll_tag(part: ScrollPart) -> u32 {
    tag(Slot::Scroll, scroll_item(part))
}

/// つまみとトラックを持つ `ScrollViewState` の持ち主。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ScrollHost {
    /// ページ全体。
    Page,
    /// M1 の見本。
    Demo,
    /// 仮想化リストの窓。
    Virtual(Slot),
}

const SCROLL_HOSTS: [ScrollHost; 5] = [
    ScrollHost::Page,
    ScrollHost::Demo,
    ScrollHost::Virtual(Slot::ListView),
    ScrollHost::Virtual(Slot::TreeView),
    ScrollHost::Virtual(Slot::VirtualTable),
];

impl ScrollHost {
    const fn slot(self) -> Slot {
        match self {
            Self::Page => Slot::Scroll,
            Self::Demo => Slot::ScrollView,
            Self::Virtual(slot) => slot,
        }
    }

    /// `part` の `WidgetId` の項目。
    const fn item(self, part: ScrollPart) -> Option<usize> {
        match self {
            Self::Page => scroll_item(part),
            Self::Demo => Some(demo_item(part)),
            Self::Virtual(_) => Some(VIRTUAL_SCROLL + demo_item(part)),
        }
    }

    /// `slot` の `item` が指す持ち主と部位。
    fn of(slot: Slot, item: Option<usize>) -> Option<(Self, ScrollPart)> {
        let host = match slot {
            Slot::Scroll => Self::Page,
            Slot::ScrollView => Self::Demo,
            slot if slot.can(Capability::Virtual) => Self::Virtual(slot),
            _ => return None,
        };
        SCROLL_PARTS
            .into_iter()
            .find(|&part| host.item(part) == item)
            .map(|part| (host, part))
    }
}

/// `WidgetId` の項目 がメニューの面の項目なら、その [階層, 添字]。
fn popup_item(item: Option<usize>) -> Option<(usize, usize)> {
    item.and_then(|item| item.checked_sub(POPUP))
        .map(|n| (n / 100, n % 100))
}

/// 候補を選ぶ欄。押すと候補のメニューが開く。
const DROPDOWNS: [Slot; 2] = [Slot::Picker, Slot::Combobox];
const COMBOBOX_OPTIONS: [&str; 3] = ["Spectrum", "Adobe", "Contixion"];

fn option_menu(options: &[&str]) -> MenuState {
    let mut menu = MenuState::new();
    menu.items = options
        .iter()
        .map(|label| MenuItemData::new(*label))
        .collect();
    menu
}

/// `slot` の欄の下に開く候補のメニューの面。
fn dropdown_popups(
    site: &PopupSite<'_>,
    menu: &MenuState,
    slot: Slot,
    anchor: [f32; 4],
) -> Vec<View> {
    let PopupSite {
        theme,
        scale,
        measure,
        viewport,
    } = *site;
    let place = MenuSite {
        anchor,
        placement: PopoverPlacement::Bottom,
        offset: 4.0,
        viewport,
    };
    menu.levels(theme, scale, measure, place, |part| menu_tag(slot, part))
}

/// `[x, y]` の `axis` 方向の成分。
const fn along(axis: ScrollAxis, [x, y]: [f32; 2]) -> f32 {
    match axis {
        ScrollAxis::Horizontal => x,
        ScrollAxis::Vertical => y,
    }
}

/// 直前のフレームのヒット判定の結果。`widget` はウィジェットの根の `Tree` 添字。
/// `on_card` のウィジェットでは、カードの `Tree` 添字。
#[derive(Debug, Clone, Copy)]
struct Hit {
    slot: Slot,
    item: Option<usize>,
    widget: usize,
    target: Target,
}

/// M1 の段階では、見本の `ScrollView` の寸法を測って状態へ送る。
fn measure_demo(demo: &mut ScrollViewState, stage: Stage, built: &Built, layout: &Layout, sf: f32) {
    if stage != Stage::M1 {
        return;
    }
    if let Some(action) =
        ScrollViewAction::measured(&built.tree, layout, &built.targets, demo_tag, sf)
    {
        send!(ScrollView, *demo, action);
    }
}

/// `compose` が `settle` へ渡す、1 フレーム分の画面。ウィジェットの寸法計測を状態へ戻す。
struct GalleryPage<'a> {
    scroll: &'a mut ScrollViewState,
    demo: &'a mut ScrollViewState,
    layouts: &'a mut Layouts,
    stage: Stage,
    theme: Theme,
    scale: Scale,
    viewport: [f32; 2],
    window: [f32; 2],
    sf: f32,
    bg: [f32; 4],
    content: &'a View,
    header: &'a View,
    footer: &'a View,
    popups: &'a [View],
    drag_image: Option<&'a View>,
}

impl Page for GalleryPage<'_> {
    fn view(&self) -> View {
        let [lw, lh] = self.viewport;
        View::boxed()
            .size(lw, lh)
            .fill(self.bg)
            .with(
                self.scroll
                    .view_with(
                        self.theme,
                        self.scale,
                        self.window,
                        self.content.clone(),
                        scroll_tag,
                    )
                    .at(0.0, HEADER_H),
            )
            .with(self.header.clone())
            .with(self.footer.clone())
            .with_all(self.popups.iter().cloned())
            .with_all(self.drag_image.into_iter().cloned())
            .scaled(self.sf)
    }

    fn absorb(&mut self, built: &Built, layout: &Layout) -> bool {
        let before = (
            self.scroll.clone(),
            self.demo.clone(),
            self.layouts.virtual_scrolls(),
        );
        if let Some(action) =
            ScrollViewAction::measured(&built.tree, layout, &built.targets, scroll_tag, self.sf)
        {
            send!(ScrollView, *self.scroll, action);
        }
        measure_demo(self.demo, self.stage, built, layout, self.sf);
        if self.stage == Stage::M5 {
            self.layouts.measure_virtual_rows(built, layout, self.sf);
        }
        before
            != (
                self.scroll.clone(),
                self.demo.clone(),
                self.layouts.virtual_scrolls(),
            )
    }
}

/// `compose` の事前計算結果。
struct Plan {
    header: View,
    content: View,
    footer: View,
    window: [f32; 2],
    bg: [f32; 4],
    anchor_action: Option<[f32; 4]>,
    anchor_bar: Option<[f32; 4]>,
}

fn dropdown_layers(
    site: &PopupSite<'_>,
    menus: [&MenuState; 2],
    anchors: [Option<[f32; 4]>; 2],
) -> Vec<View> {
    DROPDOWNS
        .into_iter()
        .zip(menus)
        .zip(anchors)
        .filter_map(|((slot, menu), anchor)| Some(dropdown_popups(site, menu, slot, anchor?)))
        .flatten()
        .collect()
}

/// メニュー系オーバーレイの共通描画条件。
struct PopupSite<'m> {
    theme: Theme,
    scale: Scale,
    measure: Measure<'m>,
    viewport: [f32; 2],
}

fn menu_popups(
    site: &PopupSite<'_>,
    (context, action, bar): (&ContextMenuState, &ActionMenuState, &MenuBarState),
    (anchor_action, anchor_bar): (Option<[f32; 4]>, Option<[f32; 4]>),
) -> Vec<View> {
    let PopupSite {
        theme,
        scale,
        measure,
        viewport,
    } = *site;
    let mut popups = context.overlays(theme, scale, measure, viewport, |part| {
        menu_tag(Slot::ContextMenu, part)
    });
    if let Some(anchor) = anchor_action {
        popups.extend(
            action.overlays(theme, scale, measure, anchor, viewport, |part| {
                menu_tag(Slot::ActionMenu, part)
            }),
        );
    }
    if let Some(anchor) = anchor_bar {
        popups.extend(
            bar.overlays(theme, scale, measure, anchor, viewport, |part| {
                menu_tag(Slot::MenuBar, part)
            }),
        );
    }
    popups
}

/// 操作回数のカウンタ群。
#[derive(Default)]
struct Clicks {
    button: u32,
    link: u32,
    close: u32,
}

/// 基本部品 (W1) と指標の見本の状態。
struct Basics {
    button: ButtonState,
    action_button: ActionButtonState,
    icon: IconState,
    divider: DividerState,
    link: LinkState,
    status_light: StatusLightState,
    badge: BadgeState,
    progress_bar: ProgressBarState,
    progress_circle: ProgressCircleState,
    meter: MeterState,
    level_meter: LevelMeterState,
}

impl Basics {
    fn new() -> Self {
        Self {
            button: ButtonState::new("Button"),
            action_button: ActionButtonState::new().with_label("Action"),
            icon: IconState::new(IconName::Settings),
            divider: DividerState::new(),
            link: LinkState::new("Spectrum Link", "https://spectrum.adobe.com"),
            status_light: StatusLightState::new("Active System"),
            badge: BadgeState::new("v1.12.6"),
            progress_bar: ProgressBarState::new().with_value(0.65),
            progress_circle: ProgressCircleState::new().with_value(0.4),
            meter: MeterState::new().with_label("Storage").with_progress(65.0),
            level_meter: LevelMeterState::new("Level"),
        }
    }
}

/// 入力部品 (W2) の見本の状態。
struct Forms {
    checkbox: CheckboxState,
    radio: RadioState,
    switch: SwitchState,
    slider: SliderState,
    range_slider: RangeSliderState,
    number_field: NumberFieldState,
    search: SearchState,
    field_label: FieldLabelState,
    help_text: HelpTextState,
}

impl Forms {
    fn new() -> Self {
        Self {
            checkbox: CheckboxState::new("Enable Notifications"),
            radio: RadioState::new("Option Selected"),
            switch: SwitchState::new("Dark Mode"),
            slider: SliderState::new("Volume"),
            range_slider: GalleryApp::sample_range_slider(),
            number_field: NumberFieldState::new(Some(42.0)),
            search: SearchState::new(""),
            field_label: FieldLabelState::new("User Name"),
            help_text: HelpTextState::new("Enter 8 or more characters"),
        }
    }
}

/// 重なり部品 (W3) の見本の状態。
struct Overlays {
    overlay: OverlayState,
    popover: PopoverState,
    tooltip: TooltipState,
    menu: MenuState,
    picker: PickerState,
    picker_menu: MenuState,
    combobox: ComboboxState,
    combobox_menu: MenuState,
    dialog: DialogState,
    toast: ToastState,
    tray: TrayState,
}

impl Overlays {
    fn new() -> Self {
        Self {
            overlay: OverlayState::new(),
            popover: PopoverState::new(),
            tooltip: TooltipState::new("Tooltip information"),
            menu: MenuState::new(),
            picker: PickerState::new(),
            picker_menu: option_menu(&PICKER_OPTIONS),
            combobox: ComboboxState::new(),
            combobox_menu: option_menu(&COMBOBOX_OPTIONS),
            dialog: DialogState::new("Modal Dialog"),
            toast: ToastState::new("Action saved successfully!"),
            tray: TrayState::new(),
        }
    }
}

/// 構造部品 (W4, M5) の見本の状態。
struct Layouts {
    accordion: AccordionState,
    avatar: AvatarState,
    breadcrumbs: BreadcrumbsState,
    card: CardState,
    sidenav: SidenavState,
    split_view: SplitViewState,
    table: TableState,
    list_view: ListViewState,
    tree_view: TreeViewState,
    big_table: TableState,
    big_cells: Vec<Vec<String>>,
    tabs: TabsState,
    top_nav: TopNavState,
}

impl Layouts {
    fn new() -> Self {
        Self {
            accordion: GalleryApp::sample_accordion(),
            avatar: AvatarState::new(),
            breadcrumbs: GalleryApp::sample_breadcrumbs(),
            card: CardState::new("Project Card"),
            sidenav: GalleryApp::sample_sidenav(),
            split_view: SplitViewState::new(),
            table: TableState::new(10),
            list_view: ListViewState::new(VIRTUAL_ROWS, SelectionMode::Multiple),
            tree_view: TreeViewState::new(SelectionMode::Multiple),
            big_table: TableState::new(TABLE_ROWS),
            big_cells: sample_big_cells(),
            tabs: GalleryApp::sample_tabs(),
            top_nav: GalleryApp::sample_top_nav(),
        }
    }

    /// 仮想化リストのスクロール状態の写し。
    fn virtual_scrolls(&self) -> [ScrollViewState; 3] {
        [
            self.list_view.scroll.clone(),
            self.tree_view.scroll.clone(),
            self.big_table.scroll.clone(),
        ]
    }

    fn virtual_list(&mut self, slot: Slot) -> Option<&mut dyn VirtualScroll> {
        let list: &mut dyn VirtualScroll = match slot {
            Slot::ListView => &mut self.list_view,
            Slot::TreeView => &mut self.tree_view,
            Slot::VirtualTable => &mut self.big_table,
            _ => return None,
        };
        Some(list)
    }

    /// 仮想化リストの窓と内容の寸法を測って状態へ送る。
    fn measure_virtual_rows(&mut self, built: &Built, layout: &Layout, sf: f32) {
        for slot in [Slot::ListView, Slot::TreeView, Slot::VirtualTable] {
            let measured = ScrollViewAction::measured(
                &built.tree,
                layout,
                &built.targets,
                move |part| virtual_scroll_tag(slot, part),
                sf,
            );
            if let (Some(action), Some(list)) = (measured, self.virtual_list(slot)) {
                list.scroll(action);
            }
        }
    }
}

/// 色部品 (W5) の見本の状態。
struct Colors {
    color_area: ColorAreaState,
    color_slider: ColorSliderState,
    color_wheel: ColorWheelState,
    color_field: ColorFieldState,
    swatch: SwatchState,
    swatch_group: SwatchGroupState,
}

impl Colors {
    fn new() -> Self {
        Self {
            color_area: ColorAreaState::new(),
            color_slider: ColorSliderState::new(),
            color_wheel: ColorWheelState::new(),
            color_field: ColorFieldState::new(),
            swatch: SwatchState::new([0.2, 0.5, 0.9, 1.0]),
            swatch_group: GalleryApp::sample_swatch_group(),
        }
    }
}

/// 選択とグループ (M3) の見本の状態。
struct Groups {
    action_group: ActionGroupState,
    toggle_group: ActionGroupState,
    action_button_group: ActionGroupState,
    button_group: ButtonGroupState,
    action_bar: ActionBarState,
    close_button: CloseButtonState,
}

impl Groups {
    fn new() -> Self {
        Self {
            action_group: GalleryApp::sample_group(
                ActionGroupState::new(SelectionMode::Multiple),
                true,
            ),
            toggle_group: GalleryApp::sample_group(ActionGroupState::toggle_button_group(), false),
            action_button_group: GalleryApp::sample_group(
                ActionGroupState::action_button_group(),
                false,
            ),
            button_group: GalleryApp::sample_button_group(),
            action_bar: GalleryApp::sample_action_bar(),
            close_button: CloseButtonState::new(),
        }
    }
}

struct GalleryApp {
    stage: Stage,
    theme: Theme,
    scale: Scale,
    typesetter: Typesetter,
    scene: Scene,
    gfx: Option<Gfx>,
    pointer: [f32; 2],
    scroll: ScrollViewState,
    demo: ScrollViewState,
    dpi: f32,

    tree: Option<Tree>,
    layout: Layout,
    targets: Vec<Target>,
    /// `Target::tag` から `Tree` 添字への索引。
    nodes: HashMap<u32, usize>,
    hot: Option<Slot>,
    pressed: PointerCapture,
    focus: Option<Slot>,
    shift: bool,
    clock: Clock,
    clipboard: Option<SystemClipboard>,
    clicks: Clicks,
    hot_item: Option<usize>,
    button_group_clicked: Option<usize>,
    groups: Groups,
    context_menu: ContextMenuState,
    action_menu: ActionMenuState,
    menu_bar: MenuBarState,
    layers: OverlayHost,
    bar_active: bool,
    menu_log: String,

    basics: Basics,
    dropzone: DropzoneState,
    /// 落とされた物の名前。OS のファイルは名前、内部ドラッグは行の名前。
    dropped: Vec<String>,
    /// `ListView` の表示順。添字は表示位置、値は行の番号。
    order: Vec<usize>,
    drag: RowDrag,

    text_field: TextFieldState,
    text_area: TextFieldState,
    /// フォーカス中の文字入力欄のスクロール。単一行は横、複数行は縦。
    edit: EditScroll,
    /// `text_area` の折り返し (物理 px)。
    area: AreaLines,
    area_width: f32,
    forms: Forms,

    overlays: Overlays,

    layouts: Layouts,

    colors: Colors,
}

type StageItem = (Slot, &'static str, String, View);

impl GalleryApp {
    fn new(fonts: FontSystem) -> Self {
        let mut app = Self::build(fonts);
        app.overlays.popover.open = true;
        app.overlays.tooltip.open = true;
        app.overlays.dialog.open = true;
        app.overlays.dialog.dismissable = true;
        app.overlays.toast.open = true;
        app.overlays.tray.open = true;
        app.overlays.overlay.open = true;
        for (i, label) in ["Cut", "Copy", "Paste"].into_iter().enumerate() {
            app.overlays.menu.items.push(MenuItemData {
                selected: i == 1,
                ..MenuItemData::new(label)
            });
        }
        app.overlays.menu.selected_index = Some(1);
        app.overlays.picker.value = Some(PICKER_OPTIONS[0].into());
        app.overlays.combobox = ComboboxState::with_value("Spectrum");
        app.forms.search.placeholder = Some("Search widgets...".into());
        app.text_area = TextFieldState {
            multiline: true,
            placeholder: "Notes".into(),
            ..TextFieldState::new(
                "日本語の折り返しを確認する長い文章です。変換中の文字も行内に表示されます。\nSecond line with English words that wrap at word boundaries.\n\nالسطر الرابع",
            )
        };
        app.layouts.avatar.alt_text = "Adobe Spectrum".into();
        app.layouts.accordion.open_indexes = vec![0];
        app.layouts.sidenav.selected_index = Some(0);
        app.layouts.top_nav.selected_index = Some(0);
        app.forms.slider.value = Some(40.0);
        app.layouts.table.row_count = 4;
        let _ = Table.reduce(&mut app.layouts.table, TableAction::SelectRow(1));
        app.layouts.tree_view.expanded.insert(0);
        app.reflow_tree();
        app.colors.swatch_group.selected = Some("#e00".into());
        app.colors.color_field = ColorFieldState::with_value("#3366ff");
        app.colors.color_slider.set_value(0.3);
        app.colors.color_area.set_coordinates(0.6, 0.4);
        app.colors.color_wheel.set_hue(120.0);
        app
    }

    fn set_stage(&mut self, window: &Window, stage: Stage) {
        self.set_focus(window, None);
        self.set_hot(None);
        self.hot_item = None;
        self.sync_item_hover();
        self.release();
        self.bar_active = false;
        for id in [LAYER_CONTEXT, LAYER_ACTION, LAYER_BAR] {
            self.close_layer(id);
        }
        self.layers = OverlayHost::new();
        self.stage = stage;
        send!(
            ScrollView,
            self.scroll,
            ScrollViewAction::ScrollTo([0.0, 0.0])
        );
    }

    fn sample_accordion() -> AccordionState {
        let mut state = AccordionState::new();
        state.items.push(AccordionItem::new("Section 1", "Content"));
        state.items.push(AccordionItem::new("Section 2", "Content"));
        state
    }

    fn sample_breadcrumbs() -> BreadcrumbsState {
        let mut state = BreadcrumbsState::new();
        state.items.push(BreadcrumbItem::new("Home"));
        state.items.push(BreadcrumbItem::new("Components"));
        state
    }

    fn sample_sidenav() -> SidenavState {
        let mut state = SidenavState::new();
        state.items.push(SidenavItem::new("Dashboard", "dash"));
        state.items.push(SidenavItem::new("Settings", "set"));
        state
    }

    fn sample_tabs() -> TabsState {
        let mut state = TabsState::new();
        state.items.push(TabItem::new("Tab 1"));
        state.items.push(TabItem::new("Tab 2"));
        state
    }

    fn sample_top_nav() -> TopNavState {
        let mut state = TopNavState::new();
        state.items.push(TopNavItem::new("Home"));
        state.items.push(TopNavItem::new("Docs"));
        state
    }

    fn sample_group(mut group: ActionGroupState, disable_last: bool) -> ActionGroupState {
        for (index, label) in ["Edit", "Copy", "Delete"].into_iter().enumerate() {
            let mut item = ActionButtonState::new().with_label(label);
            item.options.is_disabled = disable_last && index == 2;
            group = group.with_item(item);
        }
        group
    }

    fn sample_button_group() -> ButtonGroupState {
        ButtonGroupState::new()
            .with_item(ButtonState::new("Cancel"))
            .with_item(ButtonState::new("Save"))
    }

    fn sample_action_bar() -> ActionBarState {
        let mut state = ActionBarState::new();
        state.open = true;
        state.count = 2;
        state
    }

    fn sample_range_slider() -> RangeSliderState {
        RangeSliderState::new("Range", 0.0, 100.0).with_values(20.0, 80.0)
    }

    fn sample_swatch_group() -> SwatchGroupState {
        let mut state = SwatchGroupState::new();
        for (label, rgba) in [
            ("#e00", [0.9, 0.1, 0.1, 1.0]),
            ("#0b0", [0.1, 0.7, 0.1, 1.0]),
            ("#00e", [0.1, 0.1, 0.9, 1.0]),
        ] {
            state.items.push(SwatchGroupItem::new(label, rgba));
        }
        state
    }

    const fn empty_layout() -> Layout {
        Layout {
            rects: Vec::new(),
            clips: Vec::new(),
        }
    }

    fn sample_dropzone() -> DropzoneState {
        DropzoneState::new("Drag and drop a file")
            .with_body("OS のファイル、または一覧の行")
            .with_accepts([FILES, ROW_KIND])
    }

    fn build(fonts: FontSystem) -> Self {
        Self {
            stage: Stage::W1,
            theme: Theme::Light,
            scale: Scale::Desktop,
            typesetter: Typesetter::new(fonts),
            scene: Scene::new(2048),
            gfx: None,
            pointer: [0.0, 0.0],
            scroll: ScrollViewState::new(ScrollAxes::Vertical),
            demo: ScrollViewState::new(ScrollAxes::Vertical),
            dpi: 1.0,

            tree: None,
            layout: Self::empty_layout(),
            targets: Vec::new(),
            nodes: HashMap::new(),
            hot: None,
            pressed: PointerCapture::default(),
            focus: None,
            shift: false,
            clock: Clock::new(),
            clipboard: None,
            clicks: Clicks::default(),
            hot_item: None,
            button_group_clicked: None,
            groups: Groups::new(),

            basics: Basics::new(),
            dropzone: Self::sample_dropzone(),
            dropped: Vec::new(),
            order: (0..VIRTUAL_ROWS).collect(),
            drag: RowDrag::default(),

            text_field: TextFieldState::new("Contixion UI"),
            text_area: TextFieldState::default(),
            edit: EditScroll::default(),
            area: AreaLines::default(),
            area_width: 300.0,
            forms: Forms::new(),

            overlays: Overlays::new(),

            layouts: Layouts::new(),

            colors: Colors::new(),
            context_menu: sample_context_menu(),
            action_menu: sample_action_menu(),
            menu_bar: sample_menu_bar(),
            layers: OverlayHost::new(),
            bar_active: false,
            menu_log: String::new(),
        }
    }

    fn body(&self, text: &str) -> View {
        View::text(
            text,
            14.0,
            400.0,
            view::content_color(self.theme, self.scale, false),
        )
    }

    fn header(&self, lw: f32, bar_bg: [f32; 4], text: [f32; 4]) -> View {
        let tab_w = (lw - 40.0) / 9.0;
        let mut header = View::row()
            .size(lw, HEADER_H)
            .pad(20.0, 10.0, 20.0, 10.0)
            .fill(bar_bg);
        for (i, label) in [
            "W1: 基本",
            "W2: フォーム",
            "W3: オーバーレイ",
            "W4: ナビゲーション",
            "W5: カラー",
            "M1: スクロール",
            "M3: 選択",
            "M4: メニュー",
            "M5: 仮想化・DnD",
        ]
        .into_iter()
        .enumerate()
        {
            let active = i == self.stage as usize;
            header = header.with(
                View::row()
                    .size(tab_w, 40.0)
                    .radius(6.0)
                    .fill(if active {
                        view::token_color("accent-background-color-default", self.theme, self.scale)
                    } else {
                        view::CLEAR
                    })
                    .align_center()
                    .justify_center()
                    .with(View::text(
                        label,
                        13.0,
                        if active { 700.0 } else { 500.0 },
                        if active {
                            view::token_color("static-white-text-color", self.theme, self.scale)
                        } else {
                            text
                        },
                    )),
            );
        }
        header
    }

    /// 項目を子として持つウィジェットの項目の並び。
    fn items_mut<'a>(&self, slot: Slot, widget: &'a mut View) -> Option<&'a mut Vec<View>> {
        match slot {
            Slot::Slider
            | Slot::RangeSlider
            | Slot::Menu
            | Slot::Accordion
            | Slot::Breadcrumbs
            | Slot::Sidenav
            | Slot::TopNav
            | Slot::SwatchGroup
            | Slot::ActionGroup
            | Slot::ToggleButtonGroup
            | Slot::ActionButtonGroup
            | Slot::ButtonGroup
            | Slot::ActionBar
            | Slot::MenuBar => Some(&mut widget.children),
            Slot::Tabs if self.layouts.tabs.is_vertical() || self.layouts.tabs.quiet => {
                Some(&mut widget.children)
            }
            Slot::Tabs => widget.children.first_mut().map(|list| &mut list.children),
            _ => None,
        }
    }

    /// ウィジェット全体と、項目ごとの子をヒット対象にする。`on_card` のウィジェットは対象にしない。
    fn target_widget(&self, slot: Slot, widget: View) -> View {
        let mut widget = widget.target(tag(slot, None));
        if let Some(items) = self.items_mut(slot, &mut widget) {
            for (i, item) in items.iter_mut().enumerate() {
                item.target = Some(tag(slot, Some(i)));
            }
        }
        widget
    }

    fn reflow_tree(&mut self) {
        let rows = flatten_tree(&self.layouts.tree_view.expanded, TREE_NODES, 4);
        send!(
            TreeView,
            self.layouts.tree_view,
            TreeViewAction::SetRows(rows)
        );
    }

    fn scroll_virtual(&mut self, slot: Slot, action: ScrollViewAction) {
        if let Some(list) = self.layouts.virtual_list(slot) {
            list.scroll(action);
        }
    }

    fn activate_virtual(&mut self, hit: Hit) {
        let Some(item) = hit.item.filter(|&item| item < VIRTUAL_SCROLL) else {
            return;
        };
        let modifiers = Modifiers {
            shift: self.shift,
            ..Modifiers::default()
        };
        match hit.slot {
            Slot::ListView => {
                send!(
                    ListView,
                    self.layouts.list_view,
                    ListViewAction::Click {
                        index: item,
                        modifiers
                    }
                );
                self.begin_row_drag(item);
            }
            Slot::VirtualTable => send!(
                Table,
                self.layouts.big_table,
                TableAction::Click {
                    row: item,
                    modifiers
                }
            ),
            Slot::TreeView => {
                let (id, toggle) = item
                    .checked_sub(DISCLOSURE)
                    .map_or((item, false), |id| (id, true));
                let Ok(id) = u64::try_from(id) else {
                    return;
                };
                if toggle {
                    send!(TreeView, self.layouts.tree_view, TreeViewAction::Toggle(id));
                    self.reflow_tree();
                } else {
                    send!(
                        TreeView,
                        self.layouts.tree_view,
                        TreeViewAction::Click { id, modifiers }
                    );
                }
            }
            _ => {}
        }
    }

    /// フォーカス中の `ListView` と `TreeView` へキーを送る。消費したら `true`。
    fn list_key(&mut self, input: &Input) -> bool {
        let key = match input {
            Input::Key { key, .. } => *key,
            Input::Text(text) if text == " " => Key::Character(' '),
            _ => return false,
        };
        let step = match key {
            Key::ArrowUp => Some(FocusMove::Up),
            Key::ArrowDown => Some(FocusMove::Down),
            Key::Home => Some(FocusMove::Home),
            Key::End => Some(FocusMove::End),
            _ => None,
        };
        let activate = matches!(key, Key::Enter | Key::Character(' '));
        match self.focus {
            Some(Slot::ListView) => {
                if let Some(step) = step {
                    send!(
                        ListView,
                        self.layouts.list_view,
                        ListViewAction::Focus(step)
                    );
                    self.layouts.list_view.reveal_focused(self.scale);
                } else if activate {
                    send!(ListView, self.layouts.list_view, ListViewAction::Activate);
                } else {
                    return false;
                }
                true
            }
            Some(Slot::TreeView) => {
                let action = match (step, key) {
                    (Some(step), _) => TreeViewAction::Focus(step),
                    (None, Key::ArrowLeft) => TreeViewAction::Left,
                    (None, Key::ArrowRight) => TreeViewAction::Right,
                    _ if activate => TreeViewAction::Activate,
                    _ => return false,
                };
                send!(TreeView, self.layouts.tree_view, action);
                self.reflow_tree();
                self.layouts.tree_view.reveal_focused(self.scale);
                true
            }
            _ => false,
        }
    }

    fn stage_m5_items(&self) -> Vec<StageItem> {
        let tree_item = |id: u64, base: usize| usize::try_from(id).ok().map(|id| base + id);
        catalog!(
            self;
            ListView, "List", @view self.layouts.list_view.view_with(
                    self.theme,
                    self.scale,
                    VIRTUAL_SIZE,
                    |index| format!("Row {}", self.order.get(index).copied().unwrap_or(index)),
                    |part| match part {
                        ListViewPart::Row(index) => tag(Slot::ListView, Some(index)),
                        ListViewPart::Scroll(part) => virtual_scroll_tag(Slot::ListView, part),
                    },
                ) => ("Rows: {VIRTUAL_ROWS}, Selected: {}, Focus: {:?}", self.layouts.list_view.selection.selected().len(), self.layouts.list_view.focused);
            TreeView, "Tree", @view self.layouts.tree_view.view_with(
                    self.theme,
                    self.scale,
                    VIRTUAL_SIZE,
                    |id| format!("Node {id}"),
                    |part| match part {
                        TreeViewPart::Row(id) => tag(Slot::TreeView, tree_item(id, 0)),
                        TreeViewPart::Disclosure(id) => {
                            tag(Slot::TreeView, tree_item(id, DISCLOSURE))
                        }
                        TreeViewPart::Scroll(part) => virtual_scroll_tag(Slot::TreeView, part),
                    },
                ) => ("Visible: {}, Expanded: {}, Selected: {}, Focus: {:?}", self.layouts.tree_view.rows.len(), self.layouts.tree_view.expanded.len(), self.layouts.tree_view.selection.selected().len(), self.layouts.tree_view.focused);
            VirtualTable, "Table", @view self.layouts.big_table.view_with(
                    self.theme,
                    self.scale,
                    VIRTUAL_SIZE[1],
                    &["Name".to_string(), "Value".to_string()],
                    &self.layouts.big_cells,
                    |part| match part {
                        TablePart::Row(row) => tag(Slot::VirtualTable, Some(row)),
                        TablePart::Scroll(part) => virtual_scroll_tag(Slot::VirtualTable, part),
                    },
                ) => ("Rows: {TABLE_ROWS}, Selected: {}", self.layouts.big_table.selection.selected().len());
            Dropzone, "Dropzone", self.dropzone => ("Dropped: {}, Last: {}", self.dropped.len(), self.dropped.last().map_or("-", String::as_str));
        )
    }

    fn cards(&self, columns: usize, card_w: f32) -> View {
        let Palette {
            card_bg,
            card_border,
            text,
            sub,
            ..
        } = self.theme.palette(self.scale);
        let items = self.current_stage_items();
        let mut content = View::column().pad(24.0, 16.0, 24.0, 16.0).gap(16.0);
        for chunk in items.chunks(columns) {
            let mut row = View::row().gap(16.0).stretch();
            for (slot, role, info, widget) in chunk.iter().cloned() {
                let mut card = View::column()
                    .width(card_w)
                    .pad_all(16.0)
                    .gap(10.0)
                    .fill(card_bg)
                    .border(1.0, card_border)
                    .radius(8.0);
                let widget = self.scrolled(slot, widget);
                let widget = if slot.can(Capability::Card) {
                    card = card.target(tag(slot, None));
                    widget
                } else {
                    self.target_widget(slot, widget)
                };
                row = row.with(
                    card.with(View::text(format!("{slot:?}"), 15.0, 700.0, text))
                        .with(View::text(
                            format!("Role: {role} | {info}"),
                            11.0,
                            400.0,
                            sub,
                        ))
                        .with(View::row().pad_y(8.0).with(widget)),
                );
            }
            content = content.with(row);
        }
        content
    }

    fn footer(lw: f32, lh: f32, bg: [f32; 4], text: [f32; 4]) -> View {
        View::row()
            .size(lw, FOOTER_H)
            .at(0.0, lh - FOOTER_H)
            .pad_x(20.0)
            .align_center()
            .fill(bg)
            .with(View::text(
                "Keys: [1..6] / [Left/Right]: 段階切替 | [Wheel/↑↓/PgUp/PgDn]: スクロール | [T]: Theme | [Esc/Enter]: 入力解除 | [Click/Drag/Type]: 各ウィジェット操作",
                12.0,
                500.0,
                text,
            ))
    }

    fn plan(&mut self, lw: f32, lh: f32) -> Plan {
        let Palette {
            bg,
            bar_bg,
            text,
            sub,
            ..
        } = self.theme.palette(self.scale);

        let header = self.header(lw, bar_bg, text);

        let columns = f32_usize(((lw - 48.0 + 16.0) / (360.0 + 16.0)).floor()).max(1);
        let card_w = 16.0f32.mul_add(-usize_f32(columns - 1), lw - 48.0) / usize_f32(columns);
        self.update_area(card_w);
        let content = self.cards(columns, card_w);

        let footer = Self::footer(lw, lh, bar_bg, sub);

        let window = [lw, lh - HEADER_H - FOOTER_H];
        let anchor_action = self.anchor_of(Slot::ActionMenu, None);
        let anchor_bar = self
            .menu_bar
            .open
            .and_then(|index| self.anchor_of(Slot::MenuBar, Some(index)));
        Plan {
            header,
            content,
            footer,
            window,
            bg,
            anchor_action,
            anchor_bar,
        }
    }

    fn compose(&mut self, [win_w, win_h]: [u32; 2], sf: f32) -> Option<()> {
        self.dpi = sf;
        let (lw, lh) = (u32_f32(win_w) / sf, u32_f32(win_h) / sf);
        let Plan {
            header,
            content,
            footer,
            window,
            bg,
            anchor_action,
            anchor_bar,
        } = self.plan(lw, lh);
        let drag_image = self.drag_image();
        let dropdown_anchors = DROPDOWNS.map(|slot| {
            self.dropdown_open(slot)
                .then(|| self.anchor_of(slot, None))
                .flatten()
        });
        let (theme, scale, viewport, stage) = (self.theme, self.scale, [lw, lh], self.stage);
        let result = {
            let Self {
                typesetter,
                scroll,
                demo,
                layouts,
                context_menu,
                action_menu,
                menu_bar,
                overlays,
                ..
            } = &mut *self;
            typesetter.measuring(|measure| {
                let site = PopupSite {
                    theme,
                    scale,
                    measure,
                    viewport,
                };
                let menus = (&*context_menu, &*action_menu, &*menu_bar);
                let mut popups = menu_popups(&site, menus, (anchor_action, anchor_bar));
                let dropdown_menus = [&overlays.picker_menu, &overlays.combobox_menu];
                popups.extend(dropdown_layers(&site, dropdown_menus, dropdown_anchors));
                let mut page = GalleryPage {
                    scroll,
                    demo,
                    layouts,
                    stage,
                    theme,
                    scale,
                    viewport,
                    window,
                    sf,
                    bg,
                    content: &content,
                    header: &header,
                    footer: &footer,
                    popups: &popups,
                    drag_image: drag_image.as_ref(),
                };
                settle(&mut page, [win_w, win_h], measure)
            })
        };
        let (
            Built {
                tree,
                placed,
                icons,
                targets,
                ..
            },
            layout,
        ) = result?;

        self.scene.clear();
        let drawn = Drawn {
            tree: &tree,
            layout: &layout,
            placed: &placed,
            icons: &icons,
        };
        self.typesetter.push_scene(&mut self.scene, &drawn);

        self.layout = layout;
        self.targets = targets
            .into_iter()
            .filter(|target| WidgetId::from_tag(target.tag).is_some())
            .collect();
        self.nodes = self
            .targets
            .iter()
            .map(|target| (target.tag, tree.index(target.node)))
            .collect();
        self.tree = Some(tree);
        Some(())
    }

    fn frame(&mut self, window: &Window) {
        self.blink();
        self.tick();
        let size = window.size();
        let sf = f64_f32(window.scale_factor());
        if self.compose(size, sf).is_none() {
            return;
        }
        if self.fit_edit_scroll() && self.compose(size, sf).is_none() {
            return;
        }
        self.place_ime(window);
        if let (Some(gfx), Some(tree)) = (&mut self.gfx, &self.tree) {
            gfx.present(tree, size, &self.scene);
        }
    }

    fn current_stage_items(&self) -> Vec<StageItem> {
        match self.stage {
            Stage::W1 => self.stage_w1_items(),
            Stage::W2 => self.stage_w2_items(),
            Stage::W3 => self.stage_w3_items(),
            Stage::W4 => self.stage_w4_items(),
            Stage::W5 => self.stage_w5_items(),
            Stage::M1 => self.stage_m1_items(),
            Stage::M3 => self.stage_m3_items(),
            Stage::M4 => self.stage_m4_items(),
            Stage::M5 => self.stage_m5_items(),
        }
    }

    fn stage_w1_items(&self) -> Vec<StageItem> {
        catalog!(
            self;
            Button, "Button", self.basics.button => ("H: {:.0}px, Clicks: {}", self.basics.button.height(self.scale), self.clicks.button);
            ActionButton, "Button", self.basics.action_button => ("H: {:.0}px, Selected: {}", self.basics.action_button.height(self.scale), self.basics.action_button.is_selected);
            Icon, "Image", self.basics.icon => ("Dim: {:.0}px", self.basics.icon.dimension(self.scale));
            Divider, "Splitter", self.basics.divider => ("Thick: {:.0}px", self.basics.divider.thickness(self.scale));
            Link, "Link", self.basics.link => ("href: {}, Clicks: {}", self.basics.link.href, self.clicks.link);
            StatusLight, "Status", self.basics.status_light => ("Variant: {:?}", self.basics.status_light.variant);
            Badge, "Status", self.basics.badge => ("Variant: {:?}", self.basics.badge.variant);
            ProgressBar, "ProgressBar", self.basics.progress_bar => ("Val: {:.0}%", self.basics.progress_bar.value.unwrap_or(0.0) * 100.0);
            ProgressCircle, "ProgressBar", self.basics.progress_circle => ("Val: {:.0}%", self.basics.progress_circle.value.unwrap_or(0.0) * 100.0);
            Meter, "Meter", self.basics.meter => ("Progress: {:.0}%", self.basics.meter.progress());
            LevelMeter, "Meter", self.basics.level_meter => ("Peak dB: {}", self.basics .level_meter .peaks() .map(|peak| format!("{peak:.0}")) .collect::<Vec<_>>() .join(" / "));
        )
    }

    fn stage_w2_items(&self) -> Vec<StageItem> {
        catalog!(
            self;
            TextField, "TextInput", self.text_field => ("Text: {}", self.text_field.input.text);
            TextArea, "MultilineTextInput", @view self.text_area
                    .view_with_lines(self.theme, self.scale, self.area.lines())
                    .width(self.area_width) => ("Lines: {}", self.area.lines().len());
            Checkbox, "CheckBox", self.forms.checkbox => ("Checked: {}", self.forms.checkbox.is_selected);
            Radio, "RadioButton", self.forms.radio => ("Checked: {}", self.forms.radio.is_selected);
            Switch, "Switch", self.forms.switch => ("Checked: {}", self.forms.switch.is_selected);
            Slider, "Slider", self.forms.slider => ("Val: {:.1}", self.forms.slider.value());
            RangeSlider, "Slider", self.forms.range_slider => ("Range: {:.0} – {:.0}", self.forms.range_slider.start(), self.forms.range_slider.end());
            NumberField, "SpinButton", self.forms.number_field => ("Val: {:?}", self.forms.number_field.value);
            Search, "TextInput", self.forms.search => ("Text: {}", self.forms.search.input.text);
            FieldLabel, "Label", self.forms.field_label => ("label: {}", self.forms.field_label.label.as_deref().unwrap_or_default());
            HelpText, "Label", self.forms.help_text => ("variant: {:?}", self.forms.help_text.variant);
        )
    }

    fn stage_w3_items(&self) -> Vec<StageItem> {
        catalog!(
            self;
            Overlay, "Window", self.overlays.overlay => ("Open: {}", self.overlays.overlay.open);
            Popover, "Group", @view self.overlays.popover.view_with(
                    self.theme,
                    self.scale,
                    vec![self.body("Popover content")],
                ) => ("Open: {}", self.overlays.popover.open);
            Tooltip, "Tooltip", self.overlays.tooltip => ("Open: {}", self.overlays.tooltip.open);
            Menu, "Menu", self.overlays.menu => ("Selected: {:?}", self.overlays.menu.selected_index);
            Picker, "ComboBox", self.overlays.picker => ("Selected: {:?}", self.overlays.picker.value);
            Combobox, "ComboBox", self.overlays.combobox => ("Val: {}", self.overlays.combobox.value());
            Dialog, "Dialog", @view self.overlays.dialog.view_with(
                    self.theme,
                    self.scale,
                    vec![self.body("Dialog body text")],
                ) => ("Open: {}", self.overlays.dialog.open);
            Toast, "Alert", self.overlays.toast => ("Open: {}", self.overlays.toast.open);
            Tray, "Dialog", @view self.overlays.tray.view_with(
                    self.theme,
                    self.scale,
                    vec![self.body("Tray content")],
                ) => ("Open: {}", self.overlays.tray.open);
        )
    }

    fn stage_w4_items(&self) -> Vec<StageItem> {
        catalog!(
            self;
            Accordion, "Region", self.layouts.accordion => ("Open: {:?}", self.layouts.accordion.open_indexes);
            Avatar, "Image", self.layouts.avatar => ("Dim: {:.0}px", self.layouts.avatar.dimension(self.scale));
            Breadcrumbs, "Navigation", self.layouts.breadcrumbs => ("Selected: {:?}", self.layouts.breadcrumbs.selected_index);
            Card, "Group", @view self.layouts.card.view_with(
                    self.theme,
                    self.scale,
                    vec![view::disc(48.0, view::gray(200, self.theme, self.scale))],
                ) => ("Selected: {}", self.layouts.card.selected);
            Sidenav, "Navigation", self.layouts.sidenav => ("Selected: {:?}", self.layouts.sidenav.selected_index);
            SplitView, "Splitter", @view self.layouts.split_view.view_with(
                    self.theme,
                    self.scale,
                    vec![self.body("Pane 1"), self.body("Pane 2")],
                ) => ("Pos: {:.2}", self.layouts.split_view.position);
            Table, "Table", @view self.layouts.table.view_with(
                    self.theme,
                    self.scale,
                    TABLE_HEIGHT,
                    &["Name".to_string(), "Type".to_string()],
                    &[
                        vec!["Item 1".to_string(), "Value".to_string()],
                        vec!["Item 2".to_string(), "Value".to_string()],
                        vec!["Item 3".to_string(), "Value".to_string()],
                        vec!["Item 4".to_string(), "Value".to_string()],
                    ],
                    |part| match part {
                        TablePart::Row(row) => tag(Slot::Table, Some(row)),
                        TablePart::Scroll(_) => tag(Slot::Table, Some(POPUP)),
                    },
                ) => ("Selected: {:?}", self.layouts.table.selection.selected());
            Tabs, "TabList", self.layouts.tabs => ("Selected: {}", self.layouts.tabs.selected_index);
            TopNav, "Navigation", self.layouts.top_nav => ("Selected: {:?}", self.layouts.top_nav.selected_index);
        )
    }

    fn stage_m1_items(&self) -> Vec<StageItem> {
        let hovered = self.hot == Some(Slot::ScrollBar);
        let bar = |orientation, track| {
            let mut state = ScrollBarState::new(orientation);
            state.viewport = 100.0;
            state.content = 400.0;
            state.offset = 100.0;
            state.hovered = hovered;
            state.view(self.theme, self.scale, track, [None, None])
        };
        let fg = view::content_color(self.theme, self.scale, false);
        let rows = (1..=12).map(|n| {
            View::row()
                .size(320.0, 24.0)
                .pad_x(8.0)
                .align_center()
                .with(View::text(format!("Row {n}"), 13.0, 400.0, fg))
        });
        catalog!(
            self;
            ScrollBar, "ScrollBar", @view View::row()
                    .gap(24.0)
                    .with(bar(ScrollAxis::Vertical, 100.0))
                    .with(bar(ScrollAxis::Horizontal, 160.0)) => ("{}", "Thick: 8/12px, Thumb min: 24px".to_owned());
            ScrollView, "ScrollView", @view self.demo.view_with(
                    self.theme,
                    self.scale,
                    [320.0, 120.0],
                    View::column().with_all(rows),
                    demo_tag,
                ) => ("Offset: {:.0}, Wheel: 見本の上", self.demo.offset[1]);
        )
    }

    fn stage_m3_items(&self) -> Vec<StageItem> {
        let selected =
            |group: &ActionGroupState| format!("Selected: {:?}", group.selection.selected());
        let bar = if self.groups.action_bar.open {
            let mut actions = ActionGroupState::new(SelectionMode::None)
                .with_quiet(true)
                .with_emphasized(self.groups.action_bar.is_emphasized);
            for label in ["Edit", "Delete"] {
                actions = actions.with_item(ActionButtonState::new().with_label(label));
            }
            self.groups.action_bar.view_with(
                self.theme,
                self.scale,
                actions.view(self.theme, self.scale),
            )
        } else {
            self.body("Closed (click to reopen)")
        };
        catalog!(
            self;
            ActionGroup, "Toolbar", self.groups.action_group => ("multiple, Shift: 範囲, ←→ Home End Enter: {}", selected(&self.groups.action_group));
            ToggleButtonGroup, "RadioGroup", self.groups.toggle_group => ("selects: single, {}", selected(&self.groups.toggle_group));
            ActionButtonGroup, "Toolbar", self.groups.action_button_group => ("{}", "selects: none".to_owned());
            ButtonGroup, "Group", self.groups.button_group => ("Clicked: {:?}", self.button_group_clicked);
            ActionBar, "Group", @view bar => ("Count: {}, 左端の × で閉じる", self.groups.action_bar.count);
            CloseButton, "Button", self.groups.close_button => ("Clicks: {}", self.clicks.close);
        )
    }

    fn stage_m4_items(&self) -> Vec<StageItem> {
        let area = View::column()
            .size(300.0, 96.0)
            .pad_all(12.0)
            .border(1.0, view::gray(300, self.theme, self.scale))
            .radius(6.0)
            .with(self.body("Right-click here"));
        catalog!(
            self;
            ContextMenu, "Menu", @view area => ("右クリックで開く。画面端で反転。Last: {}", self.menu_log);
            ActionMenu, "Button", self.action_menu => ("Open: {}", self.action_menu.popover.open);
            MenuBar, "MenuBar", @view self.menu_bar.view(self.theme, self.scale, |index| {
                    tag(Slot::MenuBar, Some(index))
                }) => ("{}", "[M] でキー操作: ←→ ↑↓ Enter Esc、文字でタイプアヘッド".to_owned());
        )
    }

    fn stage_w5_items(&self) -> Vec<StageItem> {
        catalog!(
            self;
            ColorArea, "Group", @view self.colors.color_area.view_with_hue(
                    self.theme,
                    self.scale,
                    self.colors.color_wheel.hue(),
                ) => ("X: {:.2}, Y: {:.2}", self.colors.color_area.x(), self.colors.color_area.y());
            ColorSlider, "Slider", self.colors.color_slider => ("Val: {:.2}", self.colors.color_slider.value());
            ColorWheel, "Slider", self.colors.color_wheel => ("Hue: {:.0}°", self.colors.color_wheel.hue());
            ColorField, "TextInput", self.colors.color_field => ("Val: {}", self.colors.color_field.value());
            Swatch, "Button", self.colors.swatch => ("Selected: {}", self.colors.swatch.is_selected);
            SwatchGroup, "Group", self.colors.swatch_group => ("Selected: {:?}", self.colors.swatch_group.selected);
        )
    }

    /// 直前のフレームの `slot` / `item` の矩形 (論理 px の [x, y, 幅, 高さ])。
    const fn dropdown_open(&self, slot: Slot) -> bool {
        match slot {
            Slot::Picker => self.overlays.picker.open,
            Slot::Combobox => self.overlays.combobox.open,
            _ => false,
        }
    }

    const fn dropdown_menu(&self, slot: Slot) -> Option<&MenuState> {
        match slot {
            Slot::Picker => Some(&self.overlays.picker_menu),
            Slot::Combobox => Some(&self.overlays.combobox_menu),
            _ => None,
        }
    }

    fn toggle_dropdown(&mut self, slot: Slot) {
        match slot {
            Slot::Picker => send!(Picker, self.overlays.picker, PickerAction::ToggleOpen),
            Slot::Combobox => send!(Combobox, self.overlays.combobox, ComboboxAction::ToggleOpen),
            _ => {}
        }
    }

    /// 開いている候補のメニューのうち、押した対象の外にあるものを閉じる。
    fn dismiss_dropdowns(&mut self, hit: Option<Hit>) {
        let inside = hit.map(|hit| hit.slot);
        for slot in DROPDOWNS {
            if self.dropdown_open(slot) && inside != Some(slot) {
                self.toggle_dropdown(slot);
            }
        }
    }

    /// 候補 `index` を選び、メニューを閉じる。
    fn select_dropdown(&mut self, slot: Slot, index: usize) {
        let menu = match slot {
            Slot::Picker => &mut self.overlays.picker_menu,
            Slot::Combobox => &mut self.overlays.combobox_menu,
            _ => return,
        };
        send!(Menu, *menu, MenuAction::Activate { level: 0, index });
        let Some(label) = take_label(menu) else {
            return;
        };
        if slot == Slot::Picker {
            send!(Picker, self.overlays.picker, PickerAction::Select(label));
            return;
        }
        send!(
            Combobox,
            self.overlays.combobox,
            ComboboxAction::SetValue(label)
        );
        self.toggle_dropdown(slot);
    }

    fn anchor_of(&self, slot: Slot, item: Option<usize>) -> Option<[f32; 4]> {
        let r = self.rect_of(slot, item)?;
        let k = self.dpi;
        Some([r.x / k, r.y / k, r.width / k, r.height / k])
    }

    /// ポインタ下の対象が属する重なりの層。トリガー自身も含める (押下で開閉を切り替えるため)。
    const fn layer_of(hit: Hit) -> Option<u32> {
        match hit.slot {
            Slot::ContextMenu if hit.item.is_some() => Some(LAYER_CONTEXT),
            Slot::ActionMenu => Some(LAYER_ACTION),
            Slot::MenuBar => Some(LAYER_BAR),
            _ => None,
        }
    }

    fn close_layer(&mut self, id: u32) {
        match id {
            LAYER_CONTEXT => send!(ContextMenu, self.context_menu, ContextMenuAction::Close),
            LAYER_ACTION => send!(
                ActionMenu,
                self.action_menu,
                ActionMenuAction::Popover(PopoverAction::Close)
            ),
            _ => send!(MenuBar, self.menu_bar, MenuBarAction::Close),
        }
    }

    /// 開閉の状態を `layers` へ反映する。新しく開いた面は最前面へ置く。
    fn sync_layers(&mut self) {
        self.layers.sync([
            (LAYER_CONTEXT, self.context_menu.open),
            (LAYER_ACTION, self.action_menu.popover.open),
            (LAYER_BAR, self.menu_bar.open.is_some()),
        ]);
    }

    /// 外側の押下で、重なりの規則 (`OverlayStack`) が閉じた層の面を閉じる。
    fn dismiss_outside(&mut self, hit: Option<Hit>) {
        for id in self.layers.dismiss_outside(hit.and_then(Self::layer_of)) {
            self.close_layer(id);
        }
    }

    fn log_activation(&mut self) {
        let logged = take_label(&mut self.context_menu.menu)
            .or_else(|| take_label(&mut self.action_menu.menu))
            .or_else(|| {
                self.menu_bar
                    .menus
                    .iter_mut()
                    .find_map(|(_, menu)| take_label(menu))
            });
        if let Some(label) = logged {
            self.menu_log = label;
        }
    }

    fn after_menu(&mut self) {
        self.log_activation();
        self.sync_layers();
    }

    fn hover_menus(&mut self, hit: Option<Hit>) {
        let Some(Hit {
            slot,
            item: Some(item),
            ..
        }) = hit
        else {
            return;
        };
        let popup = popup_item(Some(item));
        match (slot, popup) {
            (Slot::Picker, Some((level, index))) => send!(
                Menu,
                self.overlays.picker_menu,
                MenuAction::Hover { level, index }
            ),
            (Slot::Combobox, Some((level, index))) => send!(
                Menu,
                self.overlays.combobox_menu,
                MenuAction::Hover { level, index }
            ),
            (Slot::ContextMenu, Some((level, index))) => send!(
                ContextMenu,
                self.context_menu,
                ContextMenuAction::Menu(MenuAction::Hover { level, index })
            ),
            (Slot::ActionMenu, Some((level, index))) => send!(
                ActionMenu,
                self.action_menu,
                ActionMenuAction::Menu(MenuAction::Hover { level, index })
            ),
            (Slot::MenuBar, Some((level, index))) => send!(
                MenuBar,
                self.menu_bar,
                MenuBarAction::Menu(MenuAction::Hover { level, index })
            ),
            (Slot::MenuBar, None) => send!(MenuBar, self.menu_bar, MenuBarAction::Hover(item)),
            _ => {}
        }
    }

    fn activate_menu(&mut self, hit: Hit) {
        let popup = popup_item(hit.item);
        match (hit.slot, popup, hit.item) {
            (Slot::ContextMenu, Some((level, index)), _) => send!(
                ContextMenu,
                self.context_menu,
                ContextMenuAction::Menu(MenuAction::Activate { level, index })
            ),
            (Slot::ActionMenu, Some((level, index)), _) => send!(
                ActionMenu,
                self.action_menu,
                ActionMenuAction::Menu(MenuAction::Activate { level, index })
            ),
            (Slot::ActionMenu, None, _) => send!(
                ActionMenu,
                self.action_menu,
                ActionMenuAction::Button(ActionButtonAction::Click)
            ),
            (Slot::MenuBar, Some((level, index)), _) => send!(
                MenuBar,
                self.menu_bar,
                MenuBarAction::Menu(MenuAction::Activate { level, index })
            ),
            (Slot::MenuBar, None, Some(index)) => {
                send!(MenuBar, self.menu_bar, MenuBarAction::Open(index));
            }
            _ => {}
        }
        self.after_menu();
    }

    fn on_secondary(&mut self, window: &Window) {
        let hit = self.hit_at(self.pointer, Self::band(window));
        self.dismiss_outside(hit);
        if hit.is_some_and(|hit| hit.slot == Slot::ContextMenu && hit.item.is_none()) {
            let at = [self.pointer[0] / self.dpi, self.pointer[1] / self.dpi];
            send!(
                ContextMenu,
                self.context_menu,
                ContextMenuAction::Open { at }
            );
        }
        self.sync_layers();
    }

    /// 開いているメニュー、またはキー操作中のメニューバーへキーを送る。消費したら `true`。
    fn menu_key(&mut self, input: &Input) -> bool {
        let key = match input {
            Input::Key { key, .. } => *key,
            Input::Text(text) => match (text.chars().next(), text.chars().count()) {
                (Some(c), 1) => Key::Character(c.to_ascii_lowercase()),
                _ => return false,
            },
            _ => return false,
        };
        let front = self.layers.frontmost();
        let Some(id) = front.or_else(|| self.bar_active.then_some(LAYER_BAR)) else {
            return false;
        };
        match id {
            LAYER_CONTEXT => send!(
                ContextMenu,
                self.context_menu,
                ContextMenuAction::Menu(MenuAction::Key(key))
            ),
            LAYER_ACTION => send!(ActionMenu, self.action_menu, ActionMenuAction::Key(key)),
            _ => {
                send!(MenuBar, self.menu_bar, MenuBarAction::Key(key));
                if self.menu_bar.open.is_none() && key == Key::Escape {
                    self.bar_active = false;
                    self.menu_bar.focused = None;
                }
            }
        }
        self.after_menu();
        true
    }

    fn band(window: &Window) -> [f32; 2] {
        let sf = f64_f32(window.scale_factor());
        let [_, height] = window.size();
        [HEADER_H * sf, FOOTER_H.mul_add(-sf, u32_f32(height))]
    }

    /// `band` (物理 px の [上, 下]) 内で、`point` にある最前面のヒット対象。
    fn hit_at(&self, point @ [_, y]: [f32; 2], [top, bottom]: [f32; 2]) -> Option<Hit> {
        if y < top || y >= bottom {
            return None;
        }
        let target = hit_test(self.tree.as_ref()?, &self.layout, &self.targets, point)?;
        self.hit_of(target)
    }

    fn hit_of(&self, target: Target) -> Option<Hit> {
        let id = WidgetId::from_tag(target.tag)?;
        let slot = id.slot()?;
        Some(Hit {
            slot,
            item: id.item(),
            widget: self.node_of(slot, None)?,
            target,
        })
    }

    /// 押下中の対象。押下していなければ `None`。
    fn captured(&self) -> Option<Hit> {
        self.hit_of(self.pressed.resolve(&self.targets, None)?)
    }

    /// `slot` の `item` (`None` は全体) の `Tree` 添字。
    fn node_of(&self, slot: Slot, item: Option<usize>) -> Option<usize> {
        self.nodes.get(&tag(slot, item)).copied()
    }

    fn rect_of(&self, slot: Slot, item: Option<usize>) -> Option<LayoutRect> {
        self.layout.rects.get(self.node_of(slot, item)?).copied()
    }

    /// 状態の種類によらず `Interactive` で操作できるウィジェット。
    fn interactive_mut(&mut self, slot: Slot) -> Option<&mut dyn Interactive> {
        let widget: &mut dyn Interactive = match slot {
            Slot::ScrollView => &mut self.demo,
            Slot::Button => &mut self.basics.button,
            Slot::ActionButton => &mut self.basics.action_button,
            Slot::Link => &mut self.basics.link,
            Slot::Card => &mut self.layouts.card,
            Slot::SplitView => &mut self.layouts.split_view,
            Slot::CloseButton => &mut self.groups.close_button,
            Slot::TextField => &mut self.text_field,
            Slot::TextArea => &mut self.text_area,
            Slot::Checkbox => &mut self.forms.checkbox,
            Slot::Radio => &mut self.forms.radio,
            Slot::Switch => &mut self.forms.switch,
            Slot::Slider => &mut self.forms.slider,
            Slot::RangeSlider => &mut self.forms.range_slider,
            Slot::NumberField => &mut self.forms.number_field,
            Slot::Search => &mut self.forms.search,
            Slot::Picker => &mut self.overlays.picker,
            Slot::Combobox => &mut self.overlays.combobox,
            Slot::ColorArea => &mut self.colors.color_area,
            Slot::ColorSlider => &mut self.colors.color_slider,
            Slot::ColorWheel => &mut self.colors.color_wheel,
            Slot::ColorField => &mut self.colors.color_field,
            _ => return None,
        };
        Some(widget)
    }

    fn set_hot(&mut self, hot: Option<Slot>) {
        if self.hot == hot {
            return;
        }
        self.hot = hot;
        for slot in HOVERABLE {
            if let Some(widget) = self.interactive_mut(slot) {
                widget.set_hovered(hot == Some(slot));
            }
        }
    }

    fn dispatch_focus(&mut self, slot: Slot, on: bool) {
        if on {
            self.clock.touch();
        } else if slot.can(Capability::Ime) {
            self.send_text(slot, TextInputAction::Ime(ImeEvent::Disabled));
        }
        if on && slot.can(Capability::Text) {
            let axes = if slot == Slot::TextArea {
                ScrollAxes::Vertical
            } else {
                ScrollAxes::Horizontal
            };
            self.edit.reset(axes);
        }
        match slot {
            Slot::ActionGroup | Slot::ToggleButtonGroup | Slot::ActionButtonGroup => {
                if let Some(group) = self.group_mut(slot).filter(|_| !on) {
                    group.focused_index = None;
                }
            }
            _ => {
                if let Some(widget) = self
                    .interactive_mut(slot)
                    .filter(|_| slot.can(Capability::Text))
                {
                    widget.set_focused(on);
                }
            }
        }
    }

    /// IME は文字入力欄にフォーカスがある間だけ有効にする。無効の間は `1`〜`5`・`T` 等が IME に取られない。
    fn set_focus(&mut self, window: &Window, next: Option<Hit>) {
        let slot = next.map(|hit| hit.slot);
        if self.focus != slot {
            if let Some(old) = self.focus {
                self.dispatch_focus(old, false);
            }
            if let Some(new) = slot {
                self.dispatch_focus(new, true);
            }
            self.focus = slot;
            window.set_ime_allowed(slot.is_some_and(|slot| slot.can(Capability::Ime)));
        }
    }

    fn text_edit(&self, slot: Slot) -> Option<&dyn TextEdit> {
        let edit: &dyn TextEdit = match slot {
            Slot::TextField => &self.text_field,
            Slot::TextArea => &self.text_area,
            Slot::Search => &self.forms.search,
            Slot::Combobox => &self.overlays.combobox,
            Slot::NumberField => &self.forms.number_field,
            Slot::ColorField => &self.colors.color_field,
            _ => return None,
        };
        Some(edit)
    }

    fn text_edit_mut(&mut self, slot: Slot) -> Option<&mut dyn TextEdit> {
        let edit: &mut dyn TextEdit = match slot {
            Slot::TextField => &mut self.text_field,
            Slot::TextArea => &mut self.text_area,
            Slot::Search => &mut self.forms.search,
            Slot::Combobox => &mut self.overlays.combobox,
            Slot::NumberField => &mut self.forms.number_field,
            Slot::ColorField => &mut self.colors.color_field,
            _ => return None,
        };
        Some(edit)
    }

    fn text_input(&self, slot: Slot) -> Option<&TextInputState> {
        self.text_edit(slot).map(TextEdit::input)
    }

    fn send_text(&mut self, slot: Slot, action: TextInputAction) {
        if let Some(edit) = self.text_edit_mut(slot) {
            edit.dispatch(action);
        }
    }

    fn composing(&self) -> bool {
        self.focus
            .and_then(|slot| self.text_input(slot))
            .is_some_and(|input| input.preedit.is_some())
    }

    /// 欄の根からの前順距離 (本文, キャレット)。複数行は行ごとのキャレット節を使う。
    fn text_nodes(&self, slot: Slot) -> Option<(usize, Option<usize>)> {
        let (text_node, caret) = self.text_edit(slot)?.nodes();
        Some(match slot {
            Slot::TextArea => (text_node, self.text_area.caret_node_in(self.area.lines())),
            _ => (text_node, caret),
        })
    }

    fn text_size(&self, slot: Slot) -> Size {
        self.text_edit(slot)
            .map_or_else(|| Size::from(self.text_field.size), TextEdit::size)
    }

    /// `x` (物理 px) に最も近い書記素境界へカーソルを移す。変換中は動かさない。
    fn place_caret(&mut self, hit: Hit, x: f32, extend: bool) {
        let slot = hit.slot;
        let (Some((text_node, _)), Some(input)) = (self.text_nodes(slot), self.text_input(slot))
        else {
            return;
        };
        if input.preedit.is_some() {
            return;
        }
        let text = input.text.clone();
        let Some(origin) = self
            .layout
            .rects
            .get(hit.widget + text_node + 1)
            .map(|r| r.x)
        else {
            return;
        };
        let style = TextStyle {
            size: view::font(self.text_size(slot), self.scale) * self.dpi,
            weight: 400.0,
        };
        let mut best = (f32::MAX, 0);
        for index in text
            .grapheme_indices(true)
            .map(|(index, _)| index)
            .chain([text.len()])
        {
            let Some(prefix) = text.get(..index) else {
                continue;
            };
            let (fonts, shaper) = self.typesetter.parts();
            let width = shaper
                .shape(fonts, prefix, &style)
                .map_or(0.0, |line| line.width);
            let distance = (origin + width - x).abs();
            if distance < best.0 {
                best = (distance, index);
            }
        }
        self.send_text(
            slot,
            TextInputAction::SetCursor {
                index: best.1,
                extend,
            },
        );
    }

    /// `[x, y]` (物理 px) の行と、行内で最も近い書記素境界へカーソルを移す。変換中は動かさない。
    fn place_caret_area(&mut self, hit: Hit, point: [f32; 2], extend: bool) {
        let row = |line: usize| {
            let node = self.text_area.line_node(self.area.lines(), line)?;
            self.layout.rects.get(hit.widget + node).copied()
        };
        if let Some(action) = self
            .area
            .caret_at(&self.text_area.input, row, point, extend)
        {
            self.send_text(Slot::TextArea, action);
        }
    }

    /// 複数行入力の `ArrowUp` / `ArrowDown` / `Home` / `End`。`LineMap` で添字へ変換して送る。変換中と対象外のキーは `false`。
    fn area_key(&mut self, input: &Input) -> bool {
        let Some(action) = self.area.key(&self.text_area.input, input, self.dpi) else {
            return false;
        };
        self.send_text(Slot::TextArea, action);
        true
    }

    /// フォーカス中の欄のスクロール量を、キャレットが見えるように更新する。変わったら `true`。
    fn fit_edit_scroll(&mut self) -> bool {
        let Some(slot) = self.focus.filter(|slot| slot.can(Capability::Text)) else {
            return false;
        };
        let (Some(widget), Some(nodes)) = (self.node_of(slot, None), self.text_nodes(slot)) else {
            return false;
        };
        self.edit.fit(&self.layout, widget, nodes, self.dpi)
    }

    /// フォーカス中の文字入力欄の根 (`Clip`) へ、スクロール量を設定する。
    fn scrolled(&self, slot: Slot, mut widget: View) -> View {
        if self.focus != Some(slot) || !slot.can(Capability::Text) {
            return widget;
        }
        if let Some((text_node, _)) = self.text_nodes(slot)
            && let Some(node) = widget.node_mut(text_node)
        {
            node.layout.scroll = self.edit.scroll.offset;
        }
        widget
    }

    /// `text_area` を `card_w` (論理 px) のカード内で折り返す。
    fn update_area(&mut self, card_w: f32) {
        self.area_width = (card_w - 34.0).max(192.0);
        let text = self.text_area.input.composition().text;
        let style = TextStyle {
            size: view::font(self.text_area.size.into(), self.scale) * self.dpi,
            weight: 400.0,
        };
        let wrap = (self.area_width - 24.0) * self.dpi;
        let (fonts, shaper) = self.typesetter.parts();
        self.area.wrap(shaper, fonts, &text, &style, wrap);
    }

    /// 内部ドラッグ中の端スクロールを進め、W1 を表示している間は合成した音量信号で `LevelMeter` を進める。
    fn tick(&mut self) {
        let lap = self.clock.lap();
        self.edge_scroll_list(lap.elapsed.as_secs_f32());
        if self.stage != Stage::W1 {
            return;
        }
        let t = lap.since_start.as_secs_f32();
        send!(
            LevelMeter,
            self.basics.level_meter,
            LevelMeterAction::Update {
                levels: vec![
                    swing(-30.0, 24.0, 0.5, 0.0, t),
                    swing(-24.0, 20.0, 0.35, 1.0, t)
                ],
                elapsed_ms: u32::try_from(lap.elapsed.as_millis()).unwrap_or(u32::MAX),
            }
        );
    }

    /// ドラッグ中のポインタが `ListView` の上端・下端から 24 px 以内なら、一覧をスクロールする。
    fn edge_scroll_list(&mut self, seconds: f32) {
        if self.hot != Some(Slot::ListView) || !self.drag.active() {
            return;
        }
        let Some(rect) = self.rect_of(Slot::ListView, None) else {
            return;
        };
        let y = self.pointer[1];
        let top = (y - rect.y) / self.dpi;
        let bottom = (rect.y + rect.height - y) / self.dpi;
        let speed = edge_scroll(top, EDGE_SPEED_MAX) - edge_scroll(bottom, EDGE_SPEED_MAX);
        let action = ScrollViewAction::Wheel {
            dx: 0.0,
            dy: speed * seconds,
        };
        self.scroll_virtual(Slot::ListView, action);
    }

    /// 行 `item` の押下で内部ドラッグの候補を作る。開始は `advance_drag` が移動量で決める。
    fn begin_row_drag(&mut self, item: usize) {
        self.drag
            .begin(ROW_KIND, item, self.pointer, DRAG_THRESHOLD * self.dpi);
    }

    /// ポインタの移動をドラッグへ伝え、`Dropzone` の上にある間だけ `drag_over` にする。
    fn advance_drag(&mut self) {
        let Some(kind) = self.drag.moved(self.pointer) else {
            return;
        };
        let over = self.hot == Some(Slot::Dropzone) && self.dropzone.can_accept(kind);
        let action = if over {
            DropzoneAction::DragEnter(kind)
        } else {
            DropzoneAction::DragLeave
        };
        send!(Dropzone, self.dropzone, action);
    }

    /// 解放時にドラッグを終える。`Dropzone` の上なら名前を記録し、`ListView` の上なら行を並び替える。
    fn finish_drag(&mut self) {
        let Some(release) = self.drag.finish() else {
            return;
        };
        if let Release::Dropped(payload) = release {
            if self.hot == Some(Slot::Dropzone) && self.dropzone.can_accept(payload.kind) {
                send!(Dropzone, self.dropzone, DropzoneAction::Drop(payload.kind));
                if let Some(row) = usize::try_from(payload.tag)
                    .ok()
                    .and_then(|index| self.order.get(index))
                {
                    self.dropped.push(format!("Row {row}"));
                }
            } else if self.hot == Some(Slot::ListView) {
                let target = self.hot_item.filter(|&item| item < VIRTUAL_SCROLL);
                if let Some(target) = target {
                    reorder(&mut self.order, payload.tag, target);
                }
            }
        }
        send!(Dropzone, self.dropzone, DropzoneAction::DragLeave);
    }

    /// OS のファイルがウィンドウの上に入った (`true`) か、出た (`false`)。
    fn file_hover(&mut self, on: bool) {
        let action = if on {
            DropzoneAction::DragEnter(FILES)
        } else {
            DropzoneAction::DragLeave
        };
        send!(Dropzone, self.dropzone, action);
    }

    /// OS のファイルが落とされた。受理するなら名前を記録する。
    fn file_drop(&mut self, paths: &[PathBuf]) {
        if self.dropzone.can_accept(FILES) {
            self.dropped.extend(paths.iter().map(|path| {
                path.file_name().map_or_else(
                    || path.display().to_string(),
                    |name| name.to_string_lossy().into_owned(),
                )
            }));
        }
        send!(Dropzone, self.dropzone, DropzoneAction::Drop(FILES));
    }

    /// ドラッグ中の行を示す像。ポインタの右下に置く。
    fn drag_image(&self) -> Option<View> {
        let payload = self.drag.payload()?;
        let row = self.order.get(usize::try_from(payload.tag).ok()?)?;
        let [x, y] = self.pointer;
        Some(
            View::row()
                .size(96.0, 28.0)
                .radius(6.0)
                .fill(view::token_color(
                    "accent-background-color-default",
                    self.theme,
                    self.scale,
                ))
                .align_center()
                .justify_center()
                .at(x / self.dpi + 8.0, y / self.dpi + 8.0)
                .with(View::text(
                    format!("Row {row}"),
                    13.0,
                    500.0,
                    view::token_color("static-white-text-color", self.theme, self.scale),
                )),
        )
    }

    fn blink(&mut self) {
        if let Some(slot) = self.focus.filter(|slot| slot.can(Capability::Text)) {
            let hidden = !caret_visible(self.clock.since_input());
            self.send_text(slot, TextInputAction::SetCaretHidden(hidden));
        }
    }

    /// 候補ウィンドウをキャレット (変換中でカーソルが無ければ本文の先頭) の位置へ置く。
    fn place_ime(&self, window: &Window) {
        let Some(slot) = self.focus.filter(|slot| slot.can(Capability::Ime)) else {
            return;
        };
        let (Some(widget), Some(nodes)) = (self.node_of(slot, None), self.text_nodes(slot)) else {
            return;
        };
        if let Some(area) = ime_area(&self.layout, widget, nodes) {
            window.set_ime_cursor_area(area);
        }
    }

    /// `hit` の押下状態を、押下中は `on`、離したら `!on` で各ウィジェットへ送る。項目を持つウィジェットは押した項目だけ。
    fn hold(&mut self, hit: Hit, on: bool) {
        let item = hit.item;
        match hit.slot {
            Slot::Button
            | Slot::ActionButton
            | Slot::Link
            | Slot::Slider
            | Slot::Search
            | Slot::CloseButton
            | Slot::Card => {
                if let Some(widget) = self.interactive_mut(hit.slot) {
                    widget.set_active(on);
                }
            }
            Slot::ColorArea | Slot::ColorSlider | Slot::ColorWheel | Slot::SplitView => {
                if let Some(widget) = self.interactive_mut(hit.slot) {
                    widget.set_focused(on);
                }
            }
            Slot::RangeSlider => {
                if !on {
                    send!(
                        RangeSlider,
                        self.forms.range_slider,
                        RangeSliderAction::Release
                    );
                }
            }
            Slot::ActionBar if item == Some(0) => send!(
                ActionBar,
                self.groups.action_bar,
                ActionBarAction::CloseButton(CloseButtonAction::SetActive(on))
            ),
            Slot::Accordion => {
                let section = item
                    .and_then(|ordinal| self.accordion_item(ordinal))
                    .filter(|_| on);
                send!(
                    Accordion,
                    self.layouts.accordion,
                    AccordionAction::SetActive(section)
                );
            }
            Slot::Breadcrumbs => send!(
                Breadcrumbs,
                self.layouts.breadcrumbs,
                BreadcrumbsAction::SetActive(item.and_then(crumb_index).filter(|_| on))
            ),
            Slot::Sidenav => send!(
                Sidenav,
                self.layouts.sidenav,
                SidenavAction::SetActive(item.filter(|_| on))
            ),
            Slot::TreeView => send!(
                TreeView,
                self.layouts.tree_view,
                TreeViewAction::SetActive(item.and_then(tree_row).filter(|_| on))
            ),
            _ => {}
        }
    }

    fn on_pointer_moved(&mut self, window: &Window) {
        if let Some(hit) = self.captured() {
            self.drag(hit, self.pointer);
        }
        let band = Self::band(window);
        let inside = self.pointer[1] >= band[0] && self.pointer[1] < band[1];
        send!(
            ScrollView,
            self.scroll,
            ScrollViewAction::SetHovered(inside)
        );
        let hit = self.hit_at(self.pointer, band);
        self.set_hot(hit.map(|hit| hit.slot));
        self.hot_item = hit.and_then(|hit| hit.item);
        self.sync_item_hover();
        self.hover_menus(hit);
        self.advance_drag();
    }

    /// `hot` のグループの `hot_item` だけを hover にし、他の項目の hover を外す。
    fn sync_item_hover(&mut self) {
        let (hot, item) = (self.hot, self.hot_item);
        let at = |slot: Slot| if hot == Some(slot) { item } else { None };
        for (slot, group) in [
            (Slot::ActionGroup, &mut self.groups.action_group),
            (Slot::ToggleButtonGroup, &mut self.groups.toggle_group),
            (
                Slot::ActionButtonGroup,
                &mut self.groups.action_button_group,
            ),
        ] {
            let on = at(slot);
            for index in 0..group.items.len() {
                let action = ActionButtonAction::SetHovered(on == Some(index));
                send!(
                    ActionGroup,
                    *group,
                    ActionGroupAction::Item { index, action }
                );
            }
        }
        let on = at(Slot::ButtonGroup);
        for index in 0..self.groups.button_group.items.len() {
            let action = ButtonAction::SetHovered(on == Some(index));
            send!(
                ButtonGroup,
                self.groups.button_group,
                ButtonGroupAction::Item { index, action }
            );
        }
        let close = CloseButtonAction::SetHovered(at(Slot::ActionBar) == Some(0));
        send!(
            ActionBar,
            self.groups.action_bar,
            ActionBarAction::CloseButton(close)
        );
        let section = at(Slot::Accordion).and_then(|ordinal| self.accordion_item(ordinal));
        send!(
            Accordion,
            self.layouts.accordion,
            AccordionAction::SetHovered(section)
        );
        send!(
            Breadcrumbs,
            self.layouts.breadcrumbs,
            BreadcrumbsAction::SetHovered(at(Slot::Breadcrumbs).and_then(crumb_index))
        );
        send!(
            Sidenav,
            self.layouts.sidenav,
            SidenavAction::SetHovered(at(Slot::Sidenav))
        );
        send!(
            TreeView,
            self.layouts.tree_view,
            TreeViewAction::SetHovered(at(Slot::TreeView).and_then(tree_row))
        );
    }

    const fn group_mut(&mut self, slot: Slot) -> Option<&mut ActionGroupState> {
        match slot {
            Slot::ActionGroup => Some(&mut self.groups.action_group),
            Slot::ToggleButtonGroup => Some(&mut self.groups.toggle_group),
            Slot::ActionButtonGroup => Some(&mut self.groups.action_button_group),
            _ => None,
        }
    }

    /// フォーカス中の選択グループへ roving focus のキーを送る。消費したら `true`。
    fn group_key(&mut self, input: &Input) -> bool {
        let key = match input {
            Input::Key { key, .. } => *key,
            Input::Text(text) if text == " " => Key::Character(' '),
            _ => return false,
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
        let Some(group) = self.focus.and_then(|slot| self.group_mut(slot)) else {
            return false;
        };
        send!(ActionGroup, *group, ActionGroupAction::Key(key));
        true
    }

    fn on_press(&mut self, window: &Window) {
        let [x, y] = self.pointer;
        let sf = f64_f32(window.scale_factor());
        if y < HEADER_H * sf {
            let [win_w, _] = window.size();
            let tab_w = 40.0f32.mul_add(-sf, u32_f32(win_w)) / 9.0;
            if x >= 20.0 * sf && x < 20.0f32.mul_add(sf, tab_w * 9.0) {
                let stage = match f32_usize(20.0f32.mul_add(-sf, x) / tab_w) {
                    0 => Stage::W1,
                    1 => Stage::W2,
                    2 => Stage::W3,
                    3 => Stage::W4,
                    4 => Stage::W5,
                    5 => Stage::M1,
                    6 => Stage::M3,
                    7 => Stage::M4,
                    _ => Stage::M5,
                };
                self.set_stage(window, stage);
            }
            return;
        }
        let hit = self.hit_at(self.pointer, Self::band(window));
        self.dismiss_outside(hit);
        self.dismiss_dropdowns(hit);
        if hit.is_none_or(|hit| {
            !hit.slot.can(Capability::Text)
                && !hit.slot.can(Capability::Group)
                && !hit.slot.can(Capability::List)
        }) {
            self.set_focus(window, None);
        }
        if let Some(hit) = hit {
            if hit.slot.can(Capability::Group) || hit.slot.can(Capability::List) {
                self.set_focus(window, Some(hit));
            }
            self.press(window, hit);
        }
    }

    fn press(&mut self, window: &Window, hit: Hit) {
        let at = self.pointer;
        self.pressed.begin(hit.target);
        self.hold(hit, true);
        if let Some((host, part)) = ScrollHost::of(hit.slot, hit.item) {
            self.press_scroll(host, part, at);
            return;
        }
        if DROPDOWNS.contains(&hit.slot)
            && let Some((_, index)) = popup_item(hit.item)
        {
            self.select_dropdown(hit.slot, index);
            return;
        }
        match hit.slot {
            Slot::ProgressBar
            | Slot::ProgressCircle
            | Slot::Meter
            | Slot::Slider
            | Slot::RangeSlider
            | Slot::ColorArea
            | Slot::ColorSlider
            | Slot::ColorWheel
            | Slot::SplitView => self.drag(hit, at),
            Slot::TextField
            | Slot::TextArea
            | Slot::Search
            | Slot::NumberField
            | Slot::Combobox
            | Slot::ColorField => self.press_field(window, hit, at),
            _ => self.activate(hit),
        }
    }

    fn send_scroll(&mut self, host: ScrollHost, action: ScrollViewAction) {
        match host {
            ScrollHost::Page => send!(ScrollView, self.scroll, action),
            ScrollHost::Demo => send!(ScrollView, self.demo, action),
            ScrollHost::Virtual(slot) => self.scroll_virtual(slot, action),
        }
    }

    /// つまみは押した位置を記録し、トラックは 1 ページ動かす。
    fn press_scroll(&mut self, host: ScrollHost, part: ScrollPart, pointer: [f32; 2]) {
        match part {
            ScrollPart::Thumb(axis) => {
                let Some(r) = self.rect_of(host.slot(), host.item(part)) else {
                    return;
                };
                let grab = (along(axis, pointer) - along(axis, [r.x, r.y])) / self.dpi;
                self.send_scroll(host, ScrollViewAction::ThumbPress { axis, grab });
            }
            ScrollPart::Track(axis) => {
                let Some(r) = self.rect_of(host.slot(), host.item(ScrollPart::Thumb(axis))) else {
                    return;
                };
                let dir = if along(axis, pointer) < along(axis, [r.x, r.y]) {
                    ScrollDir::Backward
                } else {
                    ScrollDir::Forward
                };
                self.send_scroll(host, ScrollViewAction::Page { axis, dir });
            }
            ScrollPart::Viewport | ScrollPart::Content => {}
        }
    }

    fn drag_scroll(&mut self, host: ScrollHost, part: ScrollPart, pointer: [f32; 2]) {
        let ScrollPart::Thumb(axis) = part else {
            return;
        };
        let Some(r) = self.rect_of(host.slot(), host.item(ScrollPart::Track(axis))) else {
            return;
        };
        let pos = (along(axis, pointer) - along(axis, [r.x, r.y])) / self.dpi;
        self.send_scroll(host, ScrollViewAction::ThumbDrag { axis, pos });
    }

    fn press_field(&mut self, window: &Window, hit: Hit, [x, y]: [f32; 2]) {
        self.set_focus(window, Some(hit));
        let Some(field) = self.layout.rects.get(hit.widget).copied() else {
            return;
        };
        let side = x >= 28.0f32.mul_add(-self.dpi, field.x + field.width);
        match hit.slot {
            Slot::TextField | Slot::ColorField => self.place_caret(hit, x, self.shift),
            Slot::TextArea => self.place_caret_area(hit, [x, y], self.shift),
            Slot::Search => {
                if side && !self.forms.search.input.text.is_empty() {
                    send!(Search, self.forms.search, SearchAction::Clear);
                } else {
                    self.place_caret(hit, x, self.shift);
                }
            }
            Slot::NumberField => {
                if side {
                    let action = if y < field.y + field.height / 2.0 {
                        NumberFieldAction::StepUp
                    } else {
                        NumberFieldAction::StepDown
                    };
                    send!(NumberField, self.forms.number_field, action);
                } else {
                    self.place_caret(hit, x, self.shift);
                }
            }
            Slot::Combobox => {
                if side {
                    self.toggle_dropdown(Slot::Combobox);
                } else {
                    self.place_caret(hit, x, self.shift);
                }
            }
            _ => {}
        }
    }

    fn activate(&mut self, hit: Hit) {
        match hit.slot {
            Slot::Checkbox => send!(Checkbox, self.forms.checkbox, CheckboxAction::Toggle),
            Slot::Radio => send!(Radio, self.forms.radio, RadioAction::Select),
            Slot::Switch => send!(Switch, self.forms.switch, SwitchAction::Toggle),
            Slot::Overlay => send!(Overlay, self.overlays.overlay, OverlayAction::Toggle),
            Slot::Popover => send!(Popover, self.overlays.popover, PopoverAction::Toggle),
            Slot::Tooltip => send!(Tooltip, self.overlays.tooltip, TooltipAction::Toggle),
            Slot::Dialog => {
                let action = if self.overlays.dialog.open {
                    DialogAction::Dismiss
                } else {
                    DialogAction::Open
                };
                send!(Dialog, self.overlays.dialog, action);
            }
            Slot::Toast => {
                let action = if self.overlays.toast.open {
                    ToastAction::Close
                } else {
                    ToastAction::Open
                };
                send!(Toast, self.overlays.toast, action);
            }
            Slot::Tray => {
                let action = if self.overlays.tray.open {
                    TrayAction::Close
                } else {
                    TrayAction::Open
                };
                send!(Tray, self.overlays.tray, action);
            }
            Slot::Picker => self.toggle_dropdown(Slot::Picker),
            Slot::CloseButton => {
                self.clicks.close += 1;
                send!(
                    CloseButton,
                    self.groups.close_button,
                    CloseButtonAction::Click
                );
            }
            Slot::Card => send!(Card, self.layouts.card, CardAction::ToggleSelected),
            Slot::Swatch => send!(Swatch, self.colors.swatch, SwatchAction::ToggleSelected),
            Slot::Menu
            | Slot::Accordion
            | Slot::Breadcrumbs
            | Slot::Sidenav
            | Slot::Table
            | Slot::Tabs
            | Slot::TopNav
            | Slot::SwatchGroup
            | Slot::ActionGroup
            | Slot::ToggleButtonGroup
            | Slot::ActionButtonGroup
            | Slot::ButtonGroup
            | Slot::ActionBar => self.activate_item(hit),
            Slot::ContextMenu | Slot::ActionMenu | Slot::MenuBar => self.activate_menu(hit),
            Slot::ListView | Slot::TreeView | Slot::VirtualTable => self.activate_virtual(hit),
            _ => {}
        }
    }

    /// 選択グループ (`slot`) の `ordinal` 番目を、Shift の状態を添えて選ぶ。
    fn select_in_group(&mut self, slot: Slot, ordinal: usize) {
        let action = ActionGroupAction::Select {
            index: ordinal,
            modifiers: Modifiers {
                shift: self.shift,
                ..Modifiers::default()
            },
        };
        match slot {
            Slot::ActionGroup => send!(ActionGroup, self.groups.action_group, action),
            Slot::ToggleButtonGroup => send!(ActionGroup, self.groups.toggle_group, action),
            _ => send!(ActionGroup, self.groups.action_button_group, action),
        }
    }

    /// `ordinal` 番目の色見本を選ぶ。選択済みなら解除する。
    fn toggle_swatch(&mut self, ordinal: usize) {
        let group = &mut self.colors.swatch_group;
        let action = match group.items.get(ordinal).map(|item| item.value.clone()) {
            Some(value) if group.selected.as_ref() == Some(&value) => {
                SwatchGroupAction::ClearSelection
            }
            Some(value) => SwatchGroupAction::Select(value),
            None => return,
        };
        send!(SwatchGroup, *group, action);
    }

    fn activate_item(&mut self, hit: Hit) {
        if hit.slot == Slot::ActionBar && hit.item.is_none() {
            send!(ActionBar, self.groups.action_bar, ActionBarAction::Open);
            return;
        }
        let Some(ordinal) = hit.item else {
            return;
        };
        match hit.slot {
            Slot::Menu => send!(Menu, self.overlays.menu, MenuAction::Select(ordinal)),
            Slot::Accordion => {
                if let Some(item) = self.accordion_item(ordinal) {
                    send!(
                        Accordion,
                        self.layouts.accordion,
                        AccordionAction::Toggle(item)
                    );
                }
            }
            Slot::Breadcrumbs => {
                if let Some(item) = crumb_index(ordinal) {
                    send!(
                        Breadcrumbs,
                        self.layouts.breadcrumbs,
                        BreadcrumbsAction::Select(item)
                    );
                }
            }
            Slot::Sidenav => send!(
                Sidenav,
                self.layouts.sidenav,
                SidenavAction::Select(ordinal)
            ),
            Slot::Table => {
                if ordinal < self.layouts.table.row_count {
                    let action = if self.layouts.table.selection.contains(&ordinal) {
                        TableAction::DeselectRow(ordinal)
                    } else {
                        TableAction::SelectRow(ordinal)
                    };
                    send!(Table, self.layouts.table, action);
                }
            }
            Slot::Tabs => {
                if self
                    .layouts
                    .tabs
                    .items
                    .get(ordinal)
                    .is_some_and(|tab| !tab.disabled)
                {
                    send!(Tabs, self.layouts.tabs, TabsAction::SelectTab(ordinal));
                }
            }
            Slot::TopNav => send!(TopNav, self.layouts.top_nav, TopNavAction::Select(ordinal)),
            Slot::ActionGroup | Slot::ToggleButtonGroup | Slot::ActionButtonGroup => {
                self.select_in_group(hit.slot, ordinal);
            }
            Slot::ButtonGroup => {
                if ordinal < self.groups.button_group.items.len() {
                    self.button_group_clicked = Some(ordinal);
                }
            }
            Slot::ActionBar if ordinal == 0 => {
                self.clicks.close += 1;
                send!(
                    ActionBar,
                    self.groups.action_bar,
                    ActionBarAction::CloseButton(CloseButtonAction::Click)
                );
            }
            Slot::SwatchGroup => self.toggle_swatch(ordinal),
            _ => {}
        }
    }

    /// 子の並びは、項目ごとに見出し、開いていれば内容、区切り線の順。
    fn accordion_item(&self, ordinal: usize) -> Option<usize> {
        let mut at = 0;
        for item in 0..self.layouts.accordion.items.len() {
            if at == ordinal {
                return Some(item);
            }
            at += if self.layouts.accordion.open_indexes.contains(&item) {
                3
            } else {
                2
            };
        }
        None
    }

    fn drag(&mut self, hit: Hit, [x, y]: [f32; 2]) {
        if let Some((host, part)) = ScrollHost::of(hit.slot, hit.item) {
            self.drag_scroll(host, part, [x, y]);
            return;
        }
        let Some(r) = self.layout.rects.get(hit.widget).copied() else {
            return;
        };
        match hit.slot {
            Slot::ProgressBar => {
                let (min, max) = (
                    self.basics.progress_bar.min_value,
                    self.basics.progress_bar.max_value,
                );
                let value = f64::from(fraction(x, r.x, r.width)).mul_add(max - min, min);
                send!(
                    ProgressBar,
                    self.basics.progress_bar,
                    ProgressBarAction::SetValue(Some(value))
                );
            }
            Slot::ProgressCircle => send!(
                ProgressCircle,
                self.basics.progress_circle,
                ProgressCircleAction::SetValue(Some(f64::from(turn_at(&r, x, y))))
            ),
            Slot::Meter => send!(
                Meter,
                self.basics.meter,
                MeterAction::SetProgress(fraction(x, r.x, r.width) * 100.0)
            ),
            Slot::TextArea => self.place_caret_area(hit, [x, y], true),
            Slot::TextField
            | Slot::Search
            | Slot::Combobox
            | Slot::NumberField
            | Slot::ColorField => self.place_caret(hit, x, true),
            Slot::Slider => self.drag_slider(x),
            Slot::RangeSlider => self.drag_range_slider(x),
            Slot::ColorArea => send!(
                ColorArea,
                self.colors.color_area,
                ColorAreaAction::SetCoordinates(
                    fraction(x, r.x, r.width),
                    1.0 - fraction(y, r.y, r.height)
                )
            ),
            Slot::ColorSlider => {
                let value = if self.colors.color_slider.is_vertical() {
                    fraction(y, r.y, r.height)
                } else {
                    fraction(x, r.x, r.width)
                };
                send!(
                    ColorSlider,
                    self.colors.color_slider,
                    ColorSliderAction::SetValue(value)
                );
            }
            Slot::ColorWheel => send!(
                ColorWheel,
                self.colors.color_wheel,
                ColorWheelAction::SetHue(turn_at(&r, x, y) * 360.0)
            ),
            Slot::SplitView => {
                let position = if self.layouts.split_view.horizontal {
                    fraction(y, r.y, r.height)
                } else {
                    fraction(x, r.x, r.width)
                };
                send!(
                    SplitView,
                    self.layouts.split_view,
                    SplitViewAction::SetPosition(position)
                );
            }
            _ => {}
        }
    }

    /// スライダーの子の 2 番目 (序数 1) がトラック。
    fn drag_slider(&mut self, x: f32) {
        let Some(track) = self.rect_of(Slot::Slider, Some(1)) else {
            return;
        };
        let (min, max, step) = (
            self.forms.slider.min_value,
            self.forms.slider.max_value,
            self.forms.slider.step,
        );
        let raw = f64::from(fraction(x, track.x, track.width)).mul_add(max - min, min);
        let value = if step > 0.0 {
            ((raw - min) / step).round().mul_add(step, min)
        } else {
            raw
        };
        send!(Slider, self.forms.slider, SliderAction::SetValue(value));
    }

    /// 範囲スライダーの子の 2 番目 (序数 1) が軌道。押下位置に近いつまみを選び、解放まで固定する。
    fn drag_range_slider(&mut self, x: f32) {
        let Some(track) = self.rect_of(Slot::RangeSlider, Some(1)) else {
            return;
        };
        let state = &self.forms.range_slider;
        let ratio = state.ratio_at(fraction(x, track.x, track.width), self.scale);
        let handle = state.active.unwrap_or_else(|| state.handle_near(ratio));
        let value = state.value_at(ratio);
        send!(
            RangeSlider,
            self.forms.range_slider,
            RangeSliderAction::Press(handle)
        );
        send!(
            RangeSlider,
            self.forms.range_slider,
            RangeSliderAction::set(handle, value)
        );
    }

    fn release(&mut self) {
        self.finish_drag();
        for host in SCROLL_HOSTS {
            self.send_scroll(host, ScrollViewAction::ThumbRelease);
        }
        let hit = self.captured();
        self.pressed.end();
        let Some(hit) = hit else {
            return;
        };
        self.hold(hit, false);
        if self.hot != Some(hit.slot) {
            return;
        }
        match hit.slot {
            Slot::Button if self.basics.button.accepts_activation() => {
                send!(Button, self.basics.button, ButtonAction::Click);
                self.clicks.button += 1;
            }
            Slot::ActionButton if self.basics.action_button.accepts_activation() => {
                send!(
                    ActionButton,
                    self.basics.action_button,
                    ActionButtonAction::ToggleSelected
                );
                send!(
                    ActionButton,
                    self.basics.action_button,
                    ActionButtonAction::Click
                );
            }
            Slot::Link => {
                send!(Link, self.basics.link, LinkAction::Click);
                self.clicks.link += 1;
            }
            _ => {}
        }
    }

    /// フォーカス中の文字入力欄が消費した入力なら `true`。Esc と Enter は、変換中でなければフォーカスを外す。
    fn edit(&mut self, window: &Window, input: &Input) -> bool {
        let area = self.focus == Some(Slot::TextArea);
        if matches!(
            input,
            Input::Key {
                key: Key::Escape,
                ..
            }
        ) || (!area
            && matches!(
                input,
                Input::Key {
                    key: Key::Enter,
                    ..
                }
            ))
        {
            if !self.composing() {
                self.set_focus(window, None);
            }
            return true;
        }
        let Some(slot) = self.focus else {
            return false;
        };
        match slot {
            Slot::TextField
            | Slot::TextArea
            | Slot::Search
            | Slot::Combobox
            | Slot::NumberField
            | Slot::ColorField => self.edit_text_input(slot, input),
            _ => {}
        }
        matches!(input, Input::Key { .. } | Input::Text(_) | Input::Ime(_))
    }

    fn edit_text_input(&mut self, slot: Slot, input: &Input) {
        let multiline = slot == Slot::TextArea;
        if multiline && self.area_key(input) {
            return;
        }
        let actions = if let Some(command) = clipboard_command(input) {
            if self.clipboard.is_none() {
                self.clipboard = SystemClipboard::new();
            }
            let state = self.text_input(slot).cloned();
            match (state, &mut self.clipboard) {
                (Some(state), Some(clipboard)) => {
                    run_command(command, &state, clipboard, multiline)
                }
                _ => Vec::new(),
            }
        } else {
            action_for(input, multiline).into_iter().collect()
        };
        for action in actions {
            self.send_text(slot, action);
        }
    }

    fn scroll_key(&mut self, input: &Input) {
        let axis = ScrollAxis::Vertical;
        let action = match input {
            Input::Key {
                key: Key::ArrowUp, ..
            } => ScrollViewAction::Step {
                axis,
                dir: ScrollDir::Backward,
            },
            Input::Key {
                key: Key::ArrowDown,
                ..
            } => ScrollViewAction::Step {
                axis,
                dir: ScrollDir::Forward,
            },
            Input::Key {
                key: Key::PageUp, ..
            } => ScrollViewAction::Page {
                axis,
                dir: ScrollDir::Backward,
            },
            Input::Key {
                key: Key::PageDown, ..
            } => ScrollViewAction::Page {
                axis,
                dir: ScrollDir::Forward,
            },
            _ => return,
        };
        send!(ScrollView, self.scroll, action);
    }

    fn shortcut(&mut self, window: &Window, text: &str) {
        match text {
            "1" => self.set_stage(window, Stage::W1),
            "2" => self.set_stage(window, Stage::W2),
            "3" => self.set_stage(window, Stage::W3),
            "4" => self.set_stage(window, Stage::W4),
            "5" => self.set_stage(window, Stage::W5),
            "6" => self.set_stage(window, Stage::M1),
            "7" => self.set_stage(window, Stage::M3),
            "8" => self.set_stage(window, Stage::M4),
            "9" => self.set_stage(window, Stage::M5),
            "m" | "M" if self.stage == Stage::M4 => {
                self.bar_active = true;
                self.menu_bar.focused = Some(0);
            }
            "t" | "T" => {
                self.theme = match self.theme {
                    Theme::Light => Theme::Dark,
                    Theme::Dark => Theme::Light,
                };
            }
            _ => {}
        }
    }
}

/// 中心 `center`、振幅 `amplitude`、周波数 `hz` (Hz)、位相 `phase` (rad) の正弦波の時刻 `t` (秒) の値。
fn swing(center: f32, amplitude: f32, hz: f32, phase: f32, t: f32) -> f32 {
    amplitude.mul_add((TAU * hz).mul_add(t, phase).sin(), center)
}

impl Handler for GalleryApp {
    fn ready(&mut self, window: &Window) {
        self.gfx = Gfx::open(window);
    }

    fn wake(&mut self, _window: &Window) {}

    fn redraw(&mut self, window: &Window) {
        self.frame(window);
    }

    fn accessibility_tree(&mut self) -> TreeUpdate {
        window_tree("contixion Gallery")
    }

    fn access_action(&mut self, _window: &Window, _request: ActionRequest) {}

    fn deadline(&mut self) -> Option<Instant> {
        let blink = self.focus.is_some_and(|slot| slot.can(Capability::Ime));
        let animate = (self.stage == Stage::W1 || self.drag.pending()).then_some(LEVEL_FRAME);
        self.clock.deadline(blink, animate)
    }

    fn input(&mut self, window: &Window, input: Input) {
        if !matches!(
            input,
            Input::PointerMoved { .. } | Input::Resized { .. } | Input::Focus(_)
        ) {
            self.clock.touch();
        }
        if self.menu_key(&input) {
            window.request_redraw();
            return;
        }
        if self.focus.is_some_and(|slot| slot.can(Capability::Group)) && self.group_key(&input) {
            window.request_redraw();
            return;
        }
        if self.focus.is_some_and(|slot| slot.can(Capability::List)) && self.list_key(&input) {
            window.request_redraw();
            return;
        }
        if self.focus.is_some() && self.edit(window, &input) {
            window.request_redraw();
            return;
        }
        match input {
            Input::Resized { width, height } => {
                if let Some(gfx) = &mut self.gfx {
                    gfx.resize([width, height]);
                }
            }
            Input::FileHovered { .. } => self.file_hover(true),
            Input::FileHoverCancelled => self.file_hover(false),
            Input::FileDropped { paths } => self.file_drop(&paths),
            Input::PointerMoved { x, y } => {
                self.pointer = [x, y];
                self.on_pointer_moved(window);
            }
            Input::PointerButton {
                button: PointerButton::Primary,
                pressed,
                modifiers,
            } => {
                self.shift = modifiers.shift;
                if pressed {
                    self.on_press(window);
                } else {
                    self.release();
                }
            }
            Input::PointerButton {
                button: PointerButton::Secondary,
                pressed: true,
                ..
            } => self.on_secondary(window),
            Input::Wheel { dx, dy, .. } => {
                let action = ScrollViewAction::Wheel { dx, dy };
                let in_area = self.hot == Some(Slot::TextArea)
                    && self.focus == Some(Slot::TextArea)
                    && self.edit.scrolls_vertically();
                if in_area {
                    send!(ScrollView, self.edit.scroll, action);
                } else if self.hot == Some(Slot::ScrollView) {
                    send!(ScrollView, self.demo, action);
                } else if let Some(slot) = self.hot.filter(|slot| slot.can(Capability::Virtual)) {
                    self.scroll_virtual(slot, action);
                } else {
                    send!(ScrollView, self.scroll, action);
                }
            }
            Input::Key {
                key: Key::ArrowUp | Key::ArrowDown | Key::PageUp | Key::PageDown,
                ..
            } => self.scroll_key(&input),
            Input::Text(text) => self.shortcut(window, &text),
            Input::Key {
                key: Key::ArrowRight,
                ..
            } => self.set_stage(window, self.stage.next()),
            Input::Key {
                key: Key::ArrowLeft,
                ..
            } => self.set_stage(window, self.stage.prev()),
            _ => {}
        }
        window.request_redraw();
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = WindowConfig {
        title: "contixion - All Widgets Showcase Gallery".to_string(),
        size: [1080, 720],
    };
    let fonts = FontSystem::system()?;
    run(config, move |_waker: Waker| GalleryApp::new(fonts))?;
    Ok(())
}

/// `start` から `extent` の区間での `value` の位置。0 から 1 に収める。
const fn fraction(value: f32, start: f32, extent: f32) -> f32 {
    if extent > 0.0 {
        ((value - start) / extent).clamp(0.0, 1.0)
    } else {
        0.0
    }
}

/// 矩形の中心から見た (`x`, `y`) の向き。真上が 0、時計回りに 1 周で 1。
fn turn_at(r: &LayoutRect, x: f32, y: f32) -> f32 {
    let (cx, cy) = (r.x + r.width / 2.0, r.y + r.height / 2.0);
    ((x - cx).atan2(cy - y) / TAU).rem_euclid(1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn id_round_trips_every_slot() {
        for (ordinal, slot) in Slot::ALL.into_iter().enumerate() {
            assert_eq!(slot as usize, ordinal);
            for item in [None, Some(0), Some(POPUP + 205)] {
                let id = WidgetId::from_tag(tag(slot, item)).unwrap();
                assert_eq!((id.slot(), id.item()), (Some(slot), item));
            }
        }
    }

    #[test]
    fn widget_internal_parts_are_not_host_tags() {
        assert_eq!(WidgetId::from_tag(5), None);
    }
}
