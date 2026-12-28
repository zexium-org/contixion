use crate::schema::AppearanceTest;
use contixion_core::Reducer;
use contixion_widgets::tokens::{Scale, Theme};
use contixion_widgets::{
    AccordionItem, AccordionState, ActionButtonState, AvatarState, BadgeState, BadgeVariant,
    BreadcrumbItem, BreadcrumbsState, ButtonState, ButtonTreatment, ButtonVariant, CardState,
    CheckboxState, ColorAreaState, ColorSliderState, ColorWheelState, ComboboxState, DialogState,
    DividerState, Dropzone, DropzoneAction, DropzoneState, FILES, FieldLabelState, HelpTextState,
    IconName, LinkState, MenuItemData, MenuState, MeterState, MeterVariant, NumberFieldState,
    PickerState, PopoverState, ProgressBarState, ProgressCircleState, RadioState, RangeSliderState,
    ScrollAxes, ScrollAxis, ScrollBarState, ScrollView, ScrollViewAction, ScrollViewState,
    SearchState, SidenavItem, SidenavState, Size, SliderState, StatusLightState,
    StatusLightVariant, SwatchGroupItem, SwatchGroupState, SwatchState, View, view,
};
use contixion_widgets_extras::{
    ActionMenuState, ColorFieldState, ContextMenuState, IconState, LevelMeter, LevelMeterAction,
    LevelMeterState, MenuBarState, OverlayState, SplitViewState,
};

pub(super) fn parse_size(s: &str) -> Size {
    match s {
        "s" => Size::S,
        "l" => Size::L,
        "xl" => Size::XL,
        _ => Size::M,
    }
}

pub(super) fn label(text: &str) -> View {
    View::text(text, 14.0, 400.0, [0.2, 0.2, 0.2, 1.0])
}

pub(super) fn sample_accordion(size: Size, theme: Theme, scale: Scale) -> View {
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

pub(super) fn sample_action_button(size: Size, theme: Theme, scale: Scale) -> View {
    let mut v = ActionButtonState::new().with_label("Action");
    v.size = size.into();
    v.view(theme, scale)
}

pub(super) fn sample_avatar(theme: Theme, scale: Scale) -> View {
    let mut v = AvatarState::new();
    v.alt_text = "Avatar".into();
    v.view(theme, scale)
}

pub(super) fn sample_badge(app: &AppearanceTest, size: Size, theme: Theme, scale: Scale) -> View {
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

pub(super) fn sample_breadcrumbs(theme: Theme, scale: Scale) -> View {
    let mut v = BreadcrumbsState::new();
    for name in ["Home", "Projects", "Current"] {
        v.items.push(BreadcrumbItem {
            label: name.into(),
            href: None,
        });
    }
    v.view(theme, scale)
}

pub(super) fn sample_button(app: &AppearanceTest, size: Size, theme: Theme, scale: Scale) -> View {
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

pub(super) fn sample_card(theme: Theme, scale: Scale) -> View {
    let mut v = CardState::new("Card title");
    v.description = Some("Subtitle".into());
    v.view(theme, scale)
}

pub(super) fn sample_checkbox(size: Size, theme: Theme, scale: Scale) -> View {
    let mut v = CheckboxState::new("Checkbox");
    v.options.size = size.into();
    v.view(theme, scale)
}

pub(super) fn sample_color_area(theme: Theme, scale: Scale) -> View {
    ColorAreaState::new()
        .with_coordinates(0.6, 0.4)
        .view(theme, scale)
}

pub(super) fn sample_color_field(theme: Theme, scale: Scale) -> View {
    ColorFieldState::with_value("#3366ff").view(theme, scale)
}

pub(super) fn sample_color_slider(theme: Theme, scale: Scale) -> View {
    ColorSliderState::new().with_value(0.3).view(theme, scale)
}

pub(super) fn sample_color_wheel(theme: Theme, scale: Scale) -> View {
    ColorWheelState::new().with_hue(120.0).view(theme, scale)
}

pub(super) fn sample_combobox(size: Size, theme: Theme, scale: Scale) -> View {
    let mut v = ComboboxState::with_value("Combobox");
    v.size = size.into();
    v.view(theme, scale)
}

pub(super) fn sample_dialog(theme: Theme, scale: Scale) -> View {
    let mut v = DialogState::new("Dialog title");
    v.open = true;
    v.dismissable = true;
    v.view_with(theme, scale, vec![label("Dialog body")])
}

pub(super) fn sample_divider(size: Size, theme: Theme, scale: Scale) -> View {
    DividerState::new().with_size(size).view(theme, scale)
}

pub(super) fn sample_field_label(size: Size, theme: Theme, scale: Scale) -> View {
    let mut v = FieldLabelState::new("Label");
    v.options.size = size.into();
    v.options.is_required = true;
    v.view(theme, scale)
}

pub(super) fn sample_help_text(size: Size, theme: Theme, scale: Scale) -> View {
    let mut v = HelpTextState::new("Help text");
    v.options.size = size.into();
    v.view(theme, scale)
}

pub(super) fn sample_icon(size: Size, theme: Theme, scale: Scale) -> View {
    IconState::new(IconName::Add)
        .with_size(size)
        .view(theme, scale)
}

pub(super) fn sample_icons_workflow(size: Size, theme: Theme, scale: Scale) -> View {
    View::column().with_all(IconName::ALL.chunks(20).map(|chunk| {
        View::row().with_all(
            chunk
                .iter()
                .map(|&name| IconState::new(name).with_size(size).view(theme, scale)),
        )
    }))
}

pub(super) fn sample_link(theme: Theme, scale: Scale) -> View {
    LinkState::new("Link", "https://example.invalid").view(theme, scale)
}

pub(super) fn sample_menu(theme: Theme, scale: Scale) -> View {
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

pub(super) fn sample_context_menu(theme: Theme, scale: Scale) -> View {
    let mut v = ContextMenuState::new();
    v.open = true;
    v.menu.items = vec![MenuItemData::new("Cut"), MenuItemData::new("Paste")];
    v.view(theme, scale)
}

pub(super) fn sample_action_menu(theme: Theme, scale: Scale) -> View {
    ActionMenuState::new().view(theme, scale)
}

pub(super) fn sample_menu_bar(theme: Theme, scale: Scale) -> View {
    let menu = MenuState::new();
    MenuBarState::new()
        .with_menu("File", menu.clone())
        .with_menu("Edit", menu)
        .view(theme, scale, |index| u32::try_from(index).unwrap_or(0))
}

pub(super) fn sample_number_field(size: Size, theme: Theme, scale: Scale) -> View {
    let mut v = NumberFieldState::new(Some(12.0));
    v.size = size.into();
    v.view(theme, scale)
}

pub(super) fn sample_overlay(theme: Theme, scale: Scale) -> View {
    let mut v = OverlayState::new();
    v.open = true;
    v.view(theme, scale)
}

pub(super) fn sample_picker(size: Size, theme: Theme, scale: Scale) -> View {
    let mut v = PickerState::new();
    v.size = size.into();
    v.value = Some("Option".into());
    v.view(theme, scale)
}

pub(super) fn sample_popover(theme: Theme, scale: Scale) -> View {
    let mut v = PopoverState::new();
    v.open = true;
    v.view_with(theme, scale, vec![label("Popover content")])
}

pub(super) fn sample_progress_bar(size: Size, theme: Theme, scale: Scale) -> View {
    let mut v = ProgressBarState::new().with_value(0.6);
    v.size = size.into();
    v.label = Some("Loading".into());
    v.show_value_label = true;
    v.view(theme, scale)
}

pub(super) fn sample_progress_circle(size: Size, theme: Theme, scale: Scale) -> View {
    let mut v = ProgressCircleState::new().with_value(0.6);
    v.size = size.into();
    v.view(theme, scale)
}

pub(super) fn sample_radio(size: Size, theme: Theme, scale: Scale) -> View {
    let mut v = RadioState::new("Radio");
    v.options.size = size.into();
    v.view(theme, scale)
}

pub(super) fn sample_search(size: Size, theme: Theme, scale: Scale) -> View {
    let mut v = SearchState::new("");
    v.options.size = size.into();
    v.options.placeholder = Some("Search".into());
    v.view(theme, scale)
}

pub(super) fn sample_sidenav(theme: Theme, scale: Scale) -> View {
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

pub(super) fn sample_slider(size: Size, theme: Theme, scale: Scale) -> View {
    let mut v = SliderState::new("Slider");
    v.size = size.into();
    v.value = Some(40.0);
    v.view(theme, scale)
}

pub(super) fn sample_range_slider(size: Size, theme: Theme, scale: Scale) -> View {
    RangeSliderState::new("Range", 0.0, 100.0)
        .with_values(20.0, 80.0)
        .with_size(size)
        .view(theme, scale)
}

pub(super) fn sample_meter(app: &AppearanceTest, size: Size, theme: Theme, scale: Scale) -> View {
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
pub(super) fn sample_dropzone(app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
    let mut state = DropzoneState::new("Drag and drop a file").with_body("or click to browse");
    if app.treatment == "drag-over" {
        let _ = Dropzone.reduce(&mut state, DropzoneAction::DragEnter(FILES));
    }
    state.view(theme, scale)
}

/// 2 チャンネル。-20 dB は 1 帯、-8 dB は 2 帯を塗る。
pub(super) fn sample_level_meter(size: Size, theme: Theme, scale: Scale) -> View {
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

pub(super) fn sample_scroll_bar(theme: Theme, scale: Scale) -> View {
    let mut v = ScrollBarState::new(ScrollAxis::Vertical);
    v.viewport = 100.0;
    v.content = 400.0;
    v.offset = 100.0;
    v.view(theme, scale, 100.0, [None, None])
}

/// 窓 160×100 に高さ 30 の 4 枚 (計 120) を置き、縦に 10 だけスクロールした状態。
pub(super) fn sample_scroll_view(theme: Theme, scale: Scale) -> View {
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

pub(super) fn sample_split_view(theme: Theme, scale: Scale) -> View {
    SplitViewState::new().view_with(theme, scale, vec![label("Pane 1"), label("Pane 2")])
}

pub(super) fn sample_status_light(
    app: &AppearanceTest,
    size: Size,
    theme: Theme,
    scale: Scale,
) -> View {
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

pub(super) fn sample_swatch(size: Size, theme: Theme, scale: Scale) -> View {
    let mut v = SwatchState::new([0.2, 0.4, 1.0, 1.0]);
    v.options.size = size.into();
    v.view(theme, scale)
}

pub(super) fn sample_swatch_group(size: Size, theme: Theme, scale: Scale) -> View {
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
