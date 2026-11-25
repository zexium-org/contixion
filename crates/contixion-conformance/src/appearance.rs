//! 外観テスト。
//!
//! 仕様表の外観行ごとに、コンポーネントの標準内容を `View` へ展開し、CPU レイアウトの結果を検証する。
//!
//! 検証内容:
//! 1. 未登録のコンポーネントは失敗とする。
//! 2. `min_nodes` が 1 以上である。
//! 3. Light / Dark の両方で、全ノードがウィジェットの矩形と交差し、全テキストが矩形内に収まる。
//! 4. Light / Dark の両方で、描画されるノード (塗り・枠・テキスト) が 1 個以上ある。
//! 5. Light / Dark の両方で、ウィジェットのノード数が `min_nodes` 以上である。
//! 6. Light / Dark の両方で、`texts` の各文字列が描画テキストに含まれる。同一文字列は個数で照合する。

use contixion_core::Reducer;
use contixion_layout::compute;
use contixion_widgets::tokens::{Scale, Theme};
use contixion_widgets::{
    AccordionItem, AccordionState, ActionBarState, ActionButtonState, ActionGroupState,
    AvatarState, BadgeState, BadgeVariant, BreadcrumbItem, BreadcrumbsState, Built,
    ButtonGroupState, ButtonState, ButtonTreatment, ButtonVariant, CardState, CheckboxState,
    CloseButtonState, ColorAreaState, ColorSliderState, ColorWheelState, ComboboxState,
    DialogState, DividerState, Dropzone, DropzoneAction, DropzoneState, FILES, FieldLabelState,
    HelpTextState, IconName, LinkState, ListView, ListViewAction, ListViewState, MenuItemData,
    MenuState, MeterState, MeterVariant, Modifiers, NumberFieldState, PickerState, PopoverState,
    ProgressBarState, ProgressCircleState, RadioState, RangeSliderState, ScrollAxes, ScrollAxis,
    ScrollBarState, ScrollView, ScrollViewAction, ScrollViewState, SearchState, SelectionMode,
    SidenavItem, SidenavState, Size, SliderState, StatusLightState, StatusLightVariant,
    SwatchGroupItem, SwatchGroupState, SwatchState, SwitchState, TabItem, Table, TableAction,
    TableState, TabsState, TextFieldState, TextRun, ToastState, TooltipState, TrayState,
    TreeRowMeta, TreeView, TreeViewAction, TreeViewState, View, view,
};
use contixion_widgets_extras::{
    ActionMenuState, ColorFieldState, ContextMenuState, IconState, LevelMeter, LevelMeterAction,
    LevelMeterState, MenuBarState, OverlayState, SplitViewState, TopNavItem, TopNavState,
};

use contixion_widgets::{
    AlertBannerState, AlertBannerVariant, AlertDialogState, AlertDialogVariant, CoachmarkState,
    ColorHandleState, ColorLoupeState, ContextualHelpState, ContextualHelpVariant,
    IllustratedMessageState, InfieldButtonKind, InfieldButtonState, TagsState, ThumbnailState,
};
use contixion_widgets_extras::{
    FieldGroupLayout, FieldGroupState, ModalKind, ModalState, UnderlayState,
};

use crate::schema::{AppearanceFailure, AppearanceTest, Spec};

const VIEWPORT: [f32; 2] = [800.0, 600.0];

/// 文字の寸法を決定的に求める。幅は全角を 1.0 em、その他を 0.55 em とし、高さは 1.3 em とする。
pub fn measure(run: &TextRun) -> [f32; 2] {
    let width: f32 = run
        .text
        .chars()
        .map(|c| if (c as u32) >= 0x2E80 { 1.0 } else { 0.55 })
        .sum();
    [width * run.size, run.size * 1.3]
}

fn parse_size(s: &str) -> Size {
    match s {
        "s" => Size::S,
        "l" => Size::L,
        "xl" => Size::XL,
        _ => Size::M,
    }
}

fn label(text: &str) -> View {
    View::text(text, 14.0, 400.0, [0.2, 0.2, 0.2, 1.0])
}

fn sample_accordion(size: Size, theme: Theme, scale: Scale) -> View {
    let mut v = AccordionState::new();
    for (title, content) in [("Section A", "Content A"), ("Section B", "Content B")] {
        v.items.push(AccordionItem {
            title: title.into(),
            content: content.into(),
        });
    }
    v.open_indexes = vec![0];
    v.size = size.into();
    v.view(theme, scale)
}

fn sample_action_button(size: Size, theme: Theme, scale: Scale) -> View {
    let mut v = ActionButtonState::new().with_label("Action");
    v.size = size.into();
    v.view(theme, scale)
}

fn sample_avatar(theme: Theme, scale: Scale) -> View {
    let mut v = AvatarState::new();
    v.alt_text = "Avatar".into();
    v.view(theme, scale)
}

fn sample_badge(app: &AppearanceTest, size: Size, theme: Theme, scale: Scale) -> View {
    let variant = if app.variant == "positive" {
        BadgeVariant::Positive
    } else {
        BadgeVariant::Neutral
    };
    BadgeState::new("Badge")
        .with_variant(variant)
        .with_size(size)
        .view(theme, scale)
}

fn sample_breadcrumbs(theme: Theme, scale: Scale) -> View {
    let mut v = BreadcrumbsState::new();
    for name in ["Home", "Projects", "Current"] {
        v.items.push(BreadcrumbItem {
            label: name.into(),
            href: None,
        });
    }
    v.view(theme, scale)
}

fn sample_button(app: &AppearanceTest, size: Size, theme: Theme, scale: Scale) -> View {
    let mut v = ButtonState::new("Button");
    v.size = size.into();
    match app.variant.as_str() {
        "accent" => v.variant = ButtonVariant::Accent,
        "secondary" => v.variant = ButtonVariant::Secondary,
        _ => {}
    }
    if app.treatment == "outline" {
        v.style = ButtonTreatment::Outline;
    }
    v.view(theme, scale)
}

fn sample_card(theme: Theme, scale: Scale) -> View {
    let mut v = CardState::new("Card title");
    v.subtitle = Some("Subtitle".into());
    v.view(theme, scale)
}

fn sample_checkbox(size: Size, theme: Theme, scale: Scale) -> View {
    let mut v = CheckboxState::new("Checkbox");
    v.options.size = size.into();
    v.view(theme, scale)
}

fn sample_color_area(theme: Theme, scale: Scale) -> View {
    ColorAreaState::new()
        .with_coordinates(0.6, 0.4)
        .view(theme, scale)
}

fn sample_color_field(theme: Theme, scale: Scale) -> View {
    ColorFieldState::with_value("#3366ff").view(theme, scale)
}

fn sample_color_slider(theme: Theme, scale: Scale) -> View {
    ColorSliderState::new().with_value(0.3).view(theme, scale)
}

fn sample_color_wheel(theme: Theme, scale: Scale) -> View {
    ColorWheelState::new().with_hue(120.0).view(theme, scale)
}

fn sample_combobox(size: Size, theme: Theme, scale: Scale) -> View {
    let mut v = ComboboxState::with_value("Combobox");
    v.size = size.into();
    v.view(theme, scale)
}

fn sample_dialog(theme: Theme, scale: Scale) -> View {
    let mut v = DialogState::new("Dialog title");
    v.open = true;
    v.dismissable = true;
    v.view_with(theme, scale, vec![label("Dialog body")])
}

fn sample_divider(size: Size, theme: Theme, scale: Scale) -> View {
    DividerState::new().with_size(size).view(theme, scale)
}

fn sample_field_label(size: Size, theme: Theme, scale: Scale) -> View {
    let mut v = FieldLabelState::new("Label");
    v.options.size = size.into();
    v.options.is_required = true;
    v.view(theme, scale)
}

fn sample_help_text(size: Size, theme: Theme, scale: Scale) -> View {
    let mut v = HelpTextState::new("Help text");
    v.options.size = size.into();
    v.view(theme, scale)
}

fn sample_icon(size: Size, theme: Theme, scale: Scale) -> View {
    IconState::new(IconName::Add)
        .with_size(size)
        .view(theme, scale)
}

fn sample_link(theme: Theme, scale: Scale) -> View {
    LinkState::new("Link", "https://example.invalid").view(theme, scale)
}

fn sample_menu(theme: Theme, scale: Scale) -> View {
    let mut v = MenuState::new();
    v.items = vec![
        MenuItemData::section("Edit"),
        MenuItemData::new("Cut").with_shortcut("Ctrl+X"),
        MenuItemData::new("Copy").with_icon(IconName::Copy),
        MenuItemData::new("Paste"),
        MenuItemData::divider(),
        MenuItemData::new("Wrap").with_checked(true),
        MenuItemData::submenu("More", vec![MenuItemData::new("Nested")]),
    ];
    v.items
        .iter_mut()
        .for_each(|item| item.selected = item.label == "Copy");
    v.view(theme, scale)
}

fn sample_context_menu(theme: Theme, scale: Scale) -> View {
    let mut v = ContextMenuState::new();
    v.open = true;
    v.menu.items = vec![MenuItemData::new("Cut"), MenuItemData::new("Paste")];
    v.view(theme, scale)
}

fn sample_action_menu(theme: Theme, scale: Scale) -> View {
    ActionMenuState::new().view(theme, scale)
}

fn sample_menu_bar(theme: Theme, scale: Scale) -> View {
    let menu = MenuState::new();
    MenuBarState::new()
        .with_menu("File", menu.clone())
        .with_menu("Edit", menu)
        .view(theme, scale, |index| u32::try_from(index).unwrap_or(0))
}

fn sample_number_field(size: Size, theme: Theme, scale: Scale) -> View {
    let mut v = NumberFieldState::new(Some(12.0));
    v.size = size.into();
    v.view(theme, scale)
}

fn sample_overlay(theme: Theme, scale: Scale) -> View {
    let mut v = OverlayState::new();
    v.open = true;
    v.view(theme, scale)
}

fn sample_picker(size: Size, theme: Theme, scale: Scale) -> View {
    let mut v = PickerState::new();
    v.size = size.into();
    v.value = Some("Option".into());
    v.view(theme, scale)
}

fn sample_popover(theme: Theme, scale: Scale) -> View {
    let mut v = PopoverState::new();
    v.open = true;
    v.view_with(theme, scale, vec![label("Popover content")])
}

fn sample_progress_bar(size: Size, theme: Theme, scale: Scale) -> View {
    let mut v = ProgressBarState::new().with_value(0.6);
    v.size = size.into();
    v.label = Some("Loading".into());
    v.show_value_label = true;
    v.view(theme, scale)
}

fn sample_progress_circle(size: Size, theme: Theme, scale: Scale) -> View {
    let mut v = ProgressCircleState::new().with_value(0.6);
    v.size = size.into();
    v.view(theme, scale)
}

fn sample_radio(size: Size, theme: Theme, scale: Scale) -> View {
    let mut v = RadioState::new("Radio");
    v.options.size = size.into();
    v.view(theme, scale)
}

fn sample_search(size: Size, theme: Theme, scale: Scale) -> View {
    let mut v = SearchState::new("");
    v.options.size = size.into();
    v.options.placeholder = Some("Search".into());
    v.view(theme, scale)
}

fn sample_sidenav(theme: Theme, scale: Scale) -> View {
    let mut v = SidenavState::new();
    for (name, value) in [("Item 1", "1"), ("Item 2", "2"), ("Item 3", "3")] {
        v.items.push(SidenavItem {
            label: name.into(),
            value: value.into(),
        });
    }
    v.selected_index = Some(0);
    v.view(theme, scale)
}

fn sample_slider(size: Size, theme: Theme, scale: Scale) -> View {
    let mut v = SliderState::new("Slider");
    v.size = size.into();
    v.value = Some(40.0);
    v.view(theme, scale)
}

fn sample_range_slider(size: Size, theme: Theme, scale: Scale) -> View {
    RangeSliderState::new("Range", 0.0, 100.0)
        .with_values(20.0, 80.0)
        .with_size(size)
        .view(theme, scale)
}

fn sample_meter(app: &AppearanceTest, size: Size, theme: Theme, scale: Scale) -> View {
    let variant = match app.variant.as_str() {
        "positive" => MeterVariant::Positive,
        "notice" => MeterVariant::Notice,
        "negative" => MeterVariant::Negative,
        _ => MeterVariant::Informative,
    };
    MeterState::new()
        .with_label("Storage")
        .with_progress(40.0)
        .with_variant(variant)
        .with_size(size)
        .with_side_label(app.treatment == "side-label")
        .view(theme, scale)
}

/// `treatment = "drag-over"` はファイルがゾーンの上にある状態。
fn sample_dropzone(app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
    let mut state = DropzoneState::new("Drag and drop a file").with_body("or click to browse");
    if app.treatment == "drag-over" {
        let _ = Dropzone.reduce(&mut state, DropzoneAction::DragEnter(FILES));
    }
    state.view(theme, scale)
}

/// 2 チャンネル。-20 dB は 1 帯、-8 dB は 2 帯を塗る。
fn sample_level_meter(size: Size, theme: Theme, scale: Scale) -> View {
    let mut v = LevelMeterState::new("Level");
    v.size = size;
    let _ = LevelMeter.reduce(
        &mut v,
        LevelMeterAction::Update {
            levels: vec![-20.0, -8.0],
            elapsed_ms: 0,
        },
    );
    v.view(theme, scale)
}

fn sample_scroll_bar(theme: Theme, scale: Scale) -> View {
    let mut v = ScrollBarState::new(ScrollAxis::Vertical);
    v.viewport = 100.0;
    v.content = 400.0;
    v.offset = 100.0;
    v.view(theme, scale, 100.0, [None, None])
}

/// 窓 160×100 に高さ 30 の 4 枚 (計 120) を置き、縦に 10 だけスクロールした状態。
fn sample_scroll_view(theme: Theme, scale: Scale) -> View {
    let mut v = ScrollViewState::new(ScrollAxes::Vertical);
    let _ = ScrollView.reduce(
        &mut v,
        ScrollViewAction::Measured {
            viewport: [160.0, 100.0],
            content: [160.0, 120.0],
        },
    );
    let _ = ScrollView.reduce(&mut v, ScrollViewAction::ScrollTo([0.0, 10.0]));
    let block = |step: u32| {
        View::boxed()
            .size(160.0, 30.0)
            .fill(view::gray(100 + 100 * step, theme, scale))
    };
    let content = View::column().with_all((0..4).map(block));
    v.view_with(theme, scale, [160.0, 100.0], content, |_| 0)
}

fn sample_split_view(theme: Theme, scale: Scale) -> View {
    SplitViewState::new().view_with(theme, scale, vec![label("Pane 1"), label("Pane 2")])
}

fn sample_status_light(app: &AppearanceTest, size: Size, theme: Theme, scale: Scale) -> View {
    let variant = if app.variant == "positive" {
        StatusLightVariant::Positive
    } else {
        StatusLightVariant::Neutral
    };
    StatusLightState::new("Status")
        .with_variant(variant)
        .with_size(size)
        .view(theme, scale)
}

fn sample_swatch(size: Size, theme: Theme, scale: Scale) -> View {
    let mut v = SwatchState::new([0.2, 0.4, 1.0, 1.0]);
    v.options.size = size.into();
    v.view(theme, scale)
}

fn sample_swatch_group(size: Size, theme: Theme, scale: Scale) -> View {
    let mut v = SwatchGroupState::new();
    for (value, color) in [
        ("a", [1.0, 0.2, 0.2, 1.0]),
        ("b", [0.2, 0.8, 0.3, 1.0]),
        ("c", [0.2, 0.4, 1.0, 1.0]),
    ] {
        v.items.push(SwatchGroupItem {
            value: value.into(),
            color,
        });
    }
    v.selected = Some("a".into());
    v.options.size = size.into();
    v.view(theme, scale)
}

fn sample_switch(size: Size, theme: Theme, scale: Scale) -> View {
    let mut v = SwitchState::new("Switch");
    v.options.size = size.into();
    v.view(theme, scale)
}

fn sample_table(theme: Theme, scale: Scale) -> View {
    let mut v = TableState::new(3);
    let _ = Table.reduce(&mut v, TableAction::SelectRow(1));
    let header = ["Name".to_string(), "Type".to_string()];
    let cells: Vec<Vec<String>> = (1..=3)
        .map(|r| vec![format!("Item {r}"), "Value".to_string()])
        .collect();
    v.view_with(theme, scale, 200.0, &header, &cells, |_| 0)
}

fn sample_list_view(theme: Theme, scale: Scale) -> View {
    let mut v = ListViewState::new(3, SelectionMode::Single);
    let _ = ListView.reduce(
        &mut v,
        ListViewAction::Click {
            index: 1,
            modifiers: Modifiers::default(),
        },
    );
    v.view_with(
        theme,
        scale,
        [240.0, 200.0],
        |index| format!("Item {}", index + 1),
        |_| 0,
    )
}

fn sample_tree_view(theme: Theme, scale: Scale) -> View {
    let mut v = TreeViewState::new(SelectionMode::Single);
    let row = |id, depth, expandable| TreeRowMeta {
        id,
        depth,
        expandable,
    };
    let rows = vec![row(1, 0, true), row(2, 1, true), row(3, 1, false)];
    let _ = TreeView.reduce(&mut v, TreeViewAction::SetRows(rows));
    let _ = TreeView.reduce(&mut v, TreeViewAction::Expand(1));
    let _ = TreeView.reduce(
        &mut v,
        TreeViewAction::Click {
            id: 2,
            modifiers: Modifiers::default(),
        },
    );
    v.view_with(
        theme,
        scale,
        [240.0, 200.0],
        |id| format!("Node {id}"),
        |_| 0,
    )
}

fn sample_tabs(theme: Theme, scale: Scale) -> View {
    let mut v = TabsState::new();
    for name in ["Tab 1", "Tab 2", "Tab 3"] {
        v.items.push(TabItem {
            label: name.into(),
            disabled: false,
        });
    }
    v.selected_index = 0;
    v.view(theme, scale)
}

fn sample_text_field(size: Size, theme: Theme, scale: Scale) -> View {
    let mut v = TextFieldState::new("");
    v.size = size.into();
    v.placeholder = "Placeholder".into();
    v.view(theme, scale)
}

fn sample_toast(theme: Theme, scale: Scale) -> View {
    let mut v = ToastState::new("Toast message");
    v.open = true;
    v.view(theme, scale)
}

fn sample_tooltip(theme: Theme, scale: Scale) -> View {
    let mut v = TooltipState::new("Tooltip");
    v.open = true;
    v.view(theme, scale)
}

fn sample_top_nav(theme: Theme, scale: Scale) -> View {
    let mut v = TopNavState::new();
    for name in ["Home", "Docs", "Blog"] {
        v.items.push(TopNavItem {
            label: name.into(),
            href: None,
        });
    }
    v.selected_index = Some(0);
    v.view(theme, scale)
}

fn sample_tray(theme: Theme, scale: Scale) -> View {
    let mut v = TrayState::new();
    v.open = true;
    v.view_with(theme, scale, vec![label("Tray content")])
}

fn group_items(group: ActionGroupState) -> ActionGroupState {
    ["One", "Two", "Three"]
        .into_iter()
        .fold(group, |group, name| {
            group.with_item(ActionButtonState::new().with_label(name))
        })
}

fn sample_action_group(app: &AppearanceTest, size: Size, theme: Theme, scale: Scale) -> View {
    let mut v = group_items(ActionGroupState::new(SelectionMode::Multiple).with_size(size))
        .with_compact(app.name.contains("compact"));
    v.selection
        .apply(contixion_widgets::SelectionAction::Toggle(1), &[0, 1, 2]);
    v.view(theme, scale)
}

fn sample_toggle_button_group(size: Size, theme: Theme, scale: Scale) -> View {
    let mut v = group_items(ActionGroupState::toggle_button_group().with_size(size));
    v.selection
        .apply(contixion_widgets::SelectionAction::Toggle(0), &[0, 1, 2]);
    v.view(theme, scale)
}

fn sample_action_button_group(size: Size, theme: Theme, scale: Scale) -> View {
    let v = group_items(ActionGroupState::action_button_group().with_size(size));
    v.view(theme, scale)
}

fn sample_button_group(app: &AppearanceTest, size: Size, theme: Theme, scale: Scale) -> View {
    let mut v = ButtonGroupState::new().with_vertical(app.name.contains("vertical"));
    v.items = vec![ButtonState::new("One"), ButtonState::new("Two")];
    v.options.size = size.into();
    v.view(theme, scale)
}

fn sample_close_button(size: Size, theme: Theme, scale: Scale) -> View {
    let mut v = CloseButtonState::new();
    v.options.size = size.into();
    v.view(theme, scale)
}

fn sample_action_bar(app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
    let mut actions = ActionGroupState::new(SelectionMode::None).with_quiet(true);
    actions.items = ["Edit", "Delete"]
        .into_iter()
        .map(|name| ActionButtonState::new().with_label(name))
        .collect();
    let mut v = ActionBarState::new();
    v.open = true;
    v.count = 2;
    v.is_emphasized = app.name.contains("emphasized");
    actions.options.is_emphasized = v.is_emphasized;
    v.view_with(theme, scale, actions.view(theme, scale))
}

fn sample_alert_banner(app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
    let variant = match app.variant.as_str() {
        "info" => AlertBannerVariant::Informative,
        "negative" => AlertBannerVariant::Negative,
        _ => AlertBannerVariant::Neutral,
    };
    AlertBannerState::new("Banner text")
        .with_variant(variant)
        .with_dismissible(app.treatment == "dismissible")
        .with_open(true)
        .view(theme, scale)
}

fn sample_alert_dialog(app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
    let variant = match app.variant.as_str() {
        "destructive" => AlertDialogVariant::Destructive,
        "warning" => AlertDialogVariant::Warning,
        _ => AlertDialogVariant::Confirmation,
    };
    AlertDialogState::new("Discard changes?", "Unsaved changes will be lost.")
        .with_variant(variant)
        .with_confirm("Discard")
        .with_cancel("Cancel")
        .view(theme, scale)
}

/// 覆いの下に「Page」の文字を置く。覆い単体では根が描画対象にならないため、親を設ける。
fn sample_underlay(theme: Theme, scale: Scale) -> View {
    View::boxed().size(320.0, 200.0).with(label("Page")).with(
        UnderlayState::new()
            .with_open(true)
            .view(theme, scale, [320.0, 200.0]),
    )
}

/// `treatment` は `fullscreen`, `takeover`。それ以外は中央に置く。
fn sample_modal(app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
    let kind = match app.treatment.as_str() {
        "fullscreen" => ModalKind::Fullscreen,
        "takeover" => ModalKind::FullscreenTakeover,
        _ => ModalKind::Default,
    };
    let body = view::surface(theme, scale)
        .pad_all(16.0)
        .with(label("Modal content"));
    ModalState::new(kind).with_open(true).view_with(
        theme,
        scale,
        [480.0, 320.0],
        [240.0, 120.0],
        body,
    )
}

/// `treatment = "open"` で面を開く。`variant = "info"` は情報のアイコン。
fn sample_contextual_help(app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
    let variant = if app.variant == "info" {
        ContextualHelpVariant::Info
    } else {
        ContextualHelpVariant::Help
    };
    ContextualHelpState::new("Permission required", "Ask an admin for access.")
        .with_variant(variant)
        .with_open(app.treatment == "open")
        .view(theme, scale)
}

/// `treatment = "horizontal"` で横に並べる。
fn sample_field_group(app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
    let layout = if app.treatment == "horizontal" {
        FieldGroupLayout::Horizontal
    } else {
        FieldGroupLayout::Vertical
    };
    FieldGroupState::new()
        .with_layout(layout)
        .with_help_text("Choose one.")
        .view_with(theme, scale, vec![label("Option A"), label("Option B")])
}

/// 削除できる 2 項目と、削除できない 1 項目。
fn sample_tags(size: Size, theme: Theme, scale: Scale) -> View {
    TagsState::new()
        .with_size(size)
        .with_item("Design", true)
        .with_item("Motion", true)
        .with_item("Audio", false)
        .view(theme, scale)
}

fn sample_infield_button(kind: InfieldButtonKind, size: Size, theme: Theme, scale: Scale) -> View {
    let mut v = InfieldButtonState::new(kind);
    v.size = size;
    v.view(theme, scale)
}

fn sample_coachmark(theme: Theme, scale: Scale) -> View {
    CoachmarkState::new("Title", "Description", 3).view(theme, scale)
}

fn sample_color_handle(theme: Theme, scale: Scale) -> View {
    ColorHandleState::new([0.2, 0.4, 1.0, 1.0]).view(theme, scale)
}

fn sample_color_loupe(theme: Theme, scale: Scale) -> View {
    ColorLoupeState::new([0.2, 0.4, 1.0, 1.0])
        .with_open(true)
        .view(theme, scale)
}

fn sample_illustrated_message(theme: Theme, scale: Scale) -> View {
    IllustratedMessageState::new("No results", "Try another search.").view_with(
        theme,
        scale,
        View::boxed().size(96.0, 96.0),
    )
}

fn sample_thumbnail(size: Size, theme: Theme, scale: Scale) -> View {
    ThumbnailState::new("Cover", [0.2, 0.4, 1.0, 1.0])
        .with_size(size)
        .view(theme, scale)
}

/// 仕様表の外観行に対応する標準内容。未登録のコンポーネントは `None`。
fn sample(component: &str, app: &AppearanceTest, theme: Theme) -> Option<View> {
    let size = parse_size(&app.size);
    let view = match component {
        "Accordion" => sample_accordion(size, theme, Scale::Desktop),
        "ActionButton" => sample_action_button(size, theme, Scale::Desktop),
        "ActionGroup" => sample_action_group(app, size, theme, Scale::Desktop),
        "ToggleButtonGroup" => sample_toggle_button_group(size, theme, Scale::Desktop),
        "ActionButtonGroup" => sample_action_button_group(size, theme, Scale::Desktop),
        "ButtonGroup" => sample_button_group(app, size, theme, Scale::Desktop),
        "CloseButton" => sample_close_button(size, theme, Scale::Desktop),
        "ActionBar" => sample_action_bar(app, theme, Scale::Desktop),
        "Avatar" => sample_avatar(theme, Scale::Desktop),
        "Badge" => sample_badge(app, size, theme, Scale::Desktop),
        "Breadcrumbs" => sample_breadcrumbs(theme, Scale::Desktop),
        "Button" => sample_button(app, size, theme, Scale::Desktop),
        "Card" => sample_card(theme, Scale::Desktop),
        "Checkbox" => sample_checkbox(size, theme, Scale::Desktop),
        "ColorArea" => sample_color_area(theme, Scale::Desktop),
        "ColorField" => sample_color_field(theme, Scale::Desktop),
        "ColorSlider" => sample_color_slider(theme, Scale::Desktop),
        "ColorWheel" => sample_color_wheel(theme, Scale::Desktop),
        "Combobox" => sample_combobox(size, theme, Scale::Desktop),
        "Dialog" => sample_dialog(theme, Scale::Desktop),
        "Divider" => sample_divider(size, theme, Scale::Desktop),
        "FieldLabel" => sample_field_label(size, theme, Scale::Desktop),
        "HelpText" => sample_help_text(size, theme, Scale::Desktop),
        "Icon" => sample_icon(size, theme, Scale::Desktop),
        "Link" => sample_link(theme, Scale::Desktop),
        "LevelMeter" => sample_level_meter(size, theme, Scale::Desktop),
        "Menu" => sample_menu(theme, Scale::Desktop),
        "ContextMenu" => sample_context_menu(theme, Scale::Desktop),
        "ActionMenu" => sample_action_menu(theme, Scale::Desktop),
        "MenuBar" => sample_menu_bar(theme, Scale::Desktop),
        "Meter" => sample_meter(app, size, theme, Scale::Desktop),
        "Dropzone" => sample_dropzone(app, theme, Scale::Desktop),
        "NumberField" => sample_number_field(size, theme, Scale::Desktop),
        "Overlay" => sample_overlay(theme, Scale::Desktop),
        "Picker" => sample_picker(size, theme, Scale::Desktop),
        "Popover" => sample_popover(theme, Scale::Desktop),
        "ProgressBar" => sample_progress_bar(size, theme, Scale::Desktop),
        "ProgressCircle" => sample_progress_circle(size, theme, Scale::Desktop),
        "Radio" => sample_radio(size, theme, Scale::Desktop),
        "RangeSlider" => sample_range_slider(size, theme, Scale::Desktop),
        "Search" => sample_search(size, theme, Scale::Desktop),
        "Sidenav" => sample_sidenav(theme, Scale::Desktop),
        "ScrollBar" => sample_scroll_bar(theme, Scale::Desktop),
        "ScrollView" => sample_scroll_view(theme, Scale::Desktop),
        "Slider" => sample_slider(size, theme, Scale::Desktop),
        "SplitView" => sample_split_view(theme, Scale::Desktop),
        "StatusLight" => sample_status_light(app, size, theme, Scale::Desktop),
        "Swatch" => sample_swatch(size, theme, Scale::Desktop),
        "SwatchGroup" => sample_swatch_group(size, theme, Scale::Desktop),
        "Switch" => sample_switch(size, theme, Scale::Desktop),
        "Table" => sample_table(theme, Scale::Desktop),
        "ListView" => sample_list_view(theme, Scale::Desktop),
        "TreeView" => sample_tree_view(theme, Scale::Desktop),
        "Tabs" => sample_tabs(theme, Scale::Desktop),
        "TextField" => sample_text_field(size, theme, Scale::Desktop),
        "Toast" => sample_toast(theme, Scale::Desktop),
        "Tooltip" => sample_tooltip(theme, Scale::Desktop),
        "TopNav" => sample_top_nav(theme, Scale::Desktop),
        "Tray" => sample_tray(theme, Scale::Desktop),
        "AlertBanner" => sample_alert_banner(app, theme, Scale::Desktop),
        "AlertDialog" => sample_alert_dialog(app, theme, Scale::Desktop),
        "Underlay" => sample_underlay(theme, Scale::Desktop),
        "Modal" => sample_modal(app, theme, Scale::Desktop),
        "ContextualHelp" => sample_contextual_help(app, theme, Scale::Desktop),
        "FieldGroup" => sample_field_group(app, theme, Scale::Desktop),
        "Tags" => sample_tags(size, theme, Scale::Desktop),
        "Coachmark" => sample_coachmark(theme, Scale::Desktop),
        "ColorHandle" => sample_color_handle(theme, Scale::Desktop),
        "ColorLoupe" => sample_color_loupe(theme, Scale::Desktop),
        "IllustratedMessage" => sample_illustrated_message(theme, Scale::Desktop),
        "Thumbnail" => sample_thumbnail(size, theme, Scale::Desktop),
        "ClearButton" => {
            sample_infield_button(InfieldButtonKind::Clear, size, theme, Scale::Desktop)
        }
        "PickerButton" => {
            sample_infield_button(InfieldButtonKind::Picker, size, theme, Scale::Desktop)
        }
        "InfieldButton" => sample_infield_button(
            InfieldButtonKind::Icon(IconName::Add),
            size,
            theme,
            Scale::Desktop,
        ),
        _ => return None,
    };
    Some(view)
}

struct Analysis {
    nodes: usize,
    texts: Vec<String>,
    problems: Vec<String>,
}

fn analyze(view: &View) -> Analysis {
    let mut problems = Vec::new();
    let Built {
        tree,
        placed,
        icons,
        root: widget,
        ..
    } = match view.build(&measure) {
        Ok(built) => built,
        Err(e) => {
            return Analysis {
                nodes: 0,
                texts: Vec::new(),
                problems: vec![format!("ツリー構築に失敗: {e}")],
            };
        }
    };
    let layout = compute(&tree, VIEWPORT);
    let Some(&root) = layout.rects.get(tree.index(widget)) else {
        problems.push("ウィジェットの矩形がない".to_string());
        return Analysis {
            nodes: 0,
            texts: Vec::new(),
            problems,
        };
    };
    if root.width <= 0.0 || root.height <= 0.0 {
        problems.push(format!(
            "ウィジェットの寸法が 0: {}x{}",
            root.width, root.height
        ));
    }
    let tol = 0.5;
    for (i, r) in layout.rects.iter().enumerate().skip(1) {
        let inside = r.x + r.width > root.x - tol
            && r.x < root.x + root.width + tol
            && r.y + r.height > root.y - tol
            && r.y < root.y + root.height + tol;
        if !inside {
            problems.push(format!("ノード {i} がウィジェットの外にある"));
        }
    }
    for p in &placed {
        let Some(&r) = layout.rects.get(tree.index(p.node)) else {
            problems.push(format!("テキスト {:?} の矩形がない", p.run.text));
            continue;
        };
        let contained = r.x >= root.x - tol
            && r.y >= root.y - tol
            && r.x + r.width <= root.x + root.width + tol
            && r.y + r.height <= root.y + root.height + tol;
        if !contained {
            problems.push(format!(
                "テキスト {:?} がウィジェットの矩形からはみ出す",
                p.run.text
            ));
        }
    }
    for icon in &icons {
        let Some(&r) = layout.rects.get(tree.index(icon.node)) else {
            problems.push(format!("アイコン {:?} の矩形がない", icon.run.name));
            continue;
        };
        let contained = r.x >= root.x - tol
            && r.y >= root.y - tol
            && r.x + r.width <= root.x + root.width + tol
            && r.y + r.height <= root.y + root.height + tol;
        if !contained {
            problems.push(format!(
                "アイコン {:?} がウィジェットの矩形からはみ出す",
                icon.run.name
            ));
        }
    }
    let painted = placed.len()
        + icons.len()
        + tree
            .paints
            .iter()
            .zip(&tree.nodes)
            .skip(1)
            .filter(|(p, node)| {
                p.fill[3] > 0.0 || (p.border_color[3] > 0.0 && node.border[0] > 0.0)
            })
            .count();
    if painted == 0 {
        problems.push("描画されるノードがない".to_string());
    }
    Analysis {
        nodes: tree.nodes.len() - 1,
        texts: placed.iter().map(|p| p.run.text.clone()).collect(),
        problems,
    }
}

fn structure_problems(app: &AppearanceTest, analysis: &Analysis) -> Vec<String> {
    let mut problems = Vec::new();
    if analysis.nodes < app.min_nodes {
        problems.push(format!(
            "ノード数が不足: min_nodes={} 実際={}",
            app.min_nodes, analysis.nodes
        ));
    }
    let mut remaining = analysis.texts.clone();
    for expected in &app.texts {
        match remaining.iter().position(|t| t == expected) {
            Some(i) => {
                remaining.swap_remove(i);
            }
            None => problems.push(format!("テキスト {expected:?} が描画されない")),
        }
    }
    problems
}

/// 外観テストを実行する。
#[must_use]
pub fn run_appearance_tests(spec: &Spec) -> Vec<AppearanceFailure> {
    let mut failures = Vec::new();
    for app in &spec.appearance {
        let fail = |failures: &mut Vec<AppearanceFailure>, message: String| {
            failures.push(AppearanceFailure {
                name: app.name.clone(),
                message,
            });
        };
        let max_diff = app.max_diff.unwrap_or(0.001);
        if max_diff > 0.001 {
            fail(
                &mut failures,
                format!("差分許容上限は 0.1% 以下でなければなりません: {max_diff}"),
            );
            continue;
        }
        if app.min_nodes == 0 {
            fail(&mut failures, "min_nodes は 1 以上を指定する".to_string());
            continue;
        }
        let component = spec.meta.component.as_str();
        for (name, theme) in [("light", Theme::Light), ("dark", Theme::Dark)] {
            let Some(view) = sample(component, app, theme) else {
                fail(
                    &mut failures,
                    format!("外観の標準内容が未登録です: {component}"),
                );
                break;
            };
            let analysis = analyze(&view);
            let structure = structure_problems(app, &analysis);
            for problem in analysis.problems.into_iter().chain(structure) {
                fail(&mut failures, format!("[{name}] {problem}"));
            }
        }
    }
    failures
}
