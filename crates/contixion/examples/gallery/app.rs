use super::*;

pub(super) struct GalleryApp {
    pub(super) stage: Stage,
    pub(super) theme: Theme,
    pub(super) scale: Scale,
    /// 描画面、場面、文字の整形、時計。
    pub(super) chrome: Chrome,
    /// ヒット索引、ポインタ・ホバー・押下・フォーカス、メニューの層。
    pub(super) ui: Ui<Slot>,
    /// 文字入力欄の編集状態。
    pub(super) editing: Editing,
    pub(super) scroll: ScrollViewState,
    pub(super) demo: ScrollViewState,

    pub(super) clicks: Clicks,
    pub(super) groups: Groups,
    pub(super) context_menu: ContextMenuState,
    pub(super) action_menu: ActionMenuState,
    pub(super) menu_bar: MenuBarState,

    pub(super) basics: Basics,
    pub(super) dropzone: DropzoneState,
    /// 落とされた物の名前。OS のファイルは名前、内部ドラッグは行の名前。
    pub(super) dropped: Vec<String>,
    /// `ListView` の表示順。添字は表示位置、値は行の番号。
    pub(super) order: Vec<usize>,

    pub(super) text_field: TextFieldState,
    pub(super) text_area: TextFieldState,
    pub(super) forms: Forms,

    pub(super) overlays: Overlays,

    pub(super) layouts: Layouts,

    pub(super) colors: Colors,
}

contixion::editor_fields!(GalleryApp, editing, chrome, scale);

pub(super) type StageItem = (Slot, &'static str, String, View);

contixion::widget_slots!(GalleryApp, ui, pub(super) enum Slot {
    Button => basics.button,
    ActionButton => basics.action_button,
    Icon,
    Divider,
    Link => basics.link,
    StatusLight,
    Badge,
    ProgressBar => basics.progress_bar [Drag],
    ProgressCircle => basics.progress_circle [Drag],
    TextField => text_field [Text, Ime],
    TextArea => text_area [Text, Ime],
    Checkbox => forms.checkbox,
    Radio => forms.radio,
    Switch => forms.switch,
    Slider => forms.slider [Drag],
    NumberField => forms.number_field [Text],
    Search => forms.search [Text, Ime],
    FieldLabel,
    HelpText,
    Overlay => overlays.overlay [Card],
    Popover => overlays.popover [Card],
    Tooltip => overlays.tooltip [Card],
    Menu => overlays.menu,
    Picker => overlays.picker,
    Combobox => overlays.combobox [Text, Ime],
    Dialog => overlays.dialog [Card],
    Toast => overlays.toast [Card],
    Tray => overlays.tray [Card],
    Accordion => layouts.accordion,
    Avatar,
    Breadcrumbs => layouts.breadcrumbs,
    Card => layouts.card,
    Sidenav => layouts.sidenav,
    SplitView => layouts.split_view [Drag],
    Table => layouts.table,
    Tabs => layouts.tabs,
    TopNav => layouts.top_nav,
    ColorArea => colors.color_area [Drag],
    ColorSlider => colors.color_slider [Drag],
    ColorWheel => colors.color_wheel [Drag],
    ColorField => colors.color_field [Text],
    Swatch => colors.swatch,
    SwatchGroup => colors.swatch_group,
    Scroll => scroll,
    ScrollBar,
    ScrollView => demo,
    ActionGroup => groups.action_group,
    ToggleButtonGroup => groups.toggle_group,
    ActionButtonGroup => groups.action_button_group,
    ButtonGroup => groups.button_group,
    ActionBar => groups.action_bar,
    CloseButton => groups.close_button,
    ContextMenu => context_menu [Layer],
    ActionMenu => action_menu [Layer],
    MenuBar => menu_bar [Layer, Keyboard],
    ListView => layouts.list_view [List, Virtual],
    TreeView => layouts.tree_view [List, Virtual],
    VirtualTable => layouts.big_table [Virtual],
    RangeSlider => forms.range_slider [Drag],
    Meter => basics.meter [Drag],
    LevelMeter,
    Dropzone => dropzone,
}
menus {
    Picker => overlays.picker_menu,
}
scrolls [
    ScrollHost::page(Slot::Scroll),
    ScrollHost::embedded(Slot::ScrollView),
    ScrollHost::window(Slot::ListView),
    ScrollHost::window(Slot::TreeView),
    ScrollHost::window(Slot::VirtualTable),
]);

impl GalleryApp {
    pub(super) fn new(fonts: FontSystem) -> Self {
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
        app.overlays.combobox = ComboboxState::with_value("Spectrum").with_items(COMBOBOX_OPTIONS);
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
        app.layouts.table.send(TableAction::SelectRow(1));
        app.layouts.tree_view.expanded.insert(0);
        app.reflow();
        app.colors.swatch_group.selected = Some("#e00".into());
        app.colors.color_field = ColorFieldState::with_value("#3366ff");
        app.colors.color_slider.set_value(0.3);
        app.colors.color_area.set_coordinates(0.6, 0.4);
        app.colors.color_wheel.set_hue(120.0);
        app
    }

    pub(super) fn set_stage(&mut self, window: &Window, stage: Stage) {
        self.reset_and_apply(window);
        self.stage = stage;
        self.scroll_page_to_top();
    }

    pub(super) fn sample_accordion() -> AccordionState {
        let mut state = AccordionState::new();
        state.items.push(AccordionItem::new("Section 1", "Content"));
        state.items.push(AccordionItem::new("Section 2", "Content"));
        state
    }

    pub(super) fn sample_breadcrumbs() -> BreadcrumbsState {
        let mut state = BreadcrumbsState::new();
        state.items.push(BreadcrumbItem::new("Home"));
        state.items.push(BreadcrumbItem::new("Components"));
        state
    }

    pub(super) fn sample_sidenav() -> SidenavState {
        let mut state = SidenavState::new();
        state.items.push(SidenavItem::new("Dashboard", "dash"));
        state.items.push(SidenavItem::new("Settings", "set"));
        state
    }

    pub(super) fn sample_tabs() -> TabsState {
        let mut state = TabsState::new();
        state.items.push(TabItem::new("Tab 1"));
        state.items.push(TabItem::new("Tab 2"));
        state
    }

    pub(super) fn sample_top_nav() -> TopNavState {
        let mut state = TopNavState::new();
        state.items.push(TopNavItem::new("Home"));
        state.items.push(TopNavItem::new("Docs"));
        state
    }

    pub(super) fn sample_group(
        mut group: ActionGroupState,
        disable_last: bool,
    ) -> ActionGroupState {
        for (index, label) in ["Edit", "Copy", "Delete"].into_iter().enumerate() {
            let mut item = ActionButtonState::new().with_label(label);
            item.options.is_disabled = disable_last && index == 2;
            group = group.with_item(item);
        }
        group
    }

    pub(super) fn sample_button_group() -> ButtonGroupState {
        ButtonGroupState::new()
            .with_item(ButtonState::new("Cancel"))
            .with_item(ButtonState::new("Save"))
    }

    pub(super) fn sample_action_bar() -> ActionBarState {
        let mut state = ActionBarState::new();
        state.open = true;
        state.count = 2;
        state
    }

    pub(super) fn sample_range_slider() -> RangeSliderState {
        RangeSliderState::new("Range", 0.0, 100.0).with_values(20.0, 80.0)
    }

    pub(super) fn sample_swatch_group() -> SwatchGroupState {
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

    pub(super) fn sample_dropzone() -> DropzoneState {
        DropzoneState::new("Drag and drop a file")
            .with_body("OS のファイル、または一覧の行")
            .with_accepts([FILES, ROW_KIND])
    }

    pub(super) fn build(fonts: FontSystem) -> Self {
        Self {
            stage: Stage::W1,
            theme: Theme::Light,
            scale: Scale::Desktop,
            chrome: Chrome::new(fonts),
            ui: Ui::new(MenuLayers::declared()),
            editing: Editing::new(),
            scroll: ScrollViewState::new(ScrollAxes::Vertical),
            demo: ScrollViewState::new(ScrollAxes::Vertical),

            clicks: Clicks::default(),
            groups: Groups::new(),

            basics: Basics::new(),
            dropzone: Self::sample_dropzone(),
            dropped: Vec::new(),
            order: (0..VIRTUAL_ROWS).collect(),

            text_field: TextFieldState::new("Contixion UI"),
            text_area: TextFieldState::default(),
            forms: Forms::new(),

            overlays: Overlays::new(),

            layouts: Layouts::new(),

            colors: Colors::new(),
            context_menu: sample_context_menu(),
            action_menu: sample_action_menu(),
            menu_bar: sample_menu_bar(),
        }
    }

    pub(super) fn body(&self, text: &str) -> View {
        View::text(
            text,
            14.0,
            400.0,
            view::content_color(self.theme, self.scale, false),
        )
    }

    pub(super) fn header(&self, lw: f32, bar_bg: [f32; 4], text: [f32; 4]) -> View {
        let tab_w = 2.0f32.mul_add(-HEADER_INSET, lw) / usize_f32(Stage::ALL.len());
        let mut header = View::row()
            .size(lw, HEADER_H)
            .pad(HEADER_INSET, 10.0, HEADER_INSET, 10.0)
            .fill(bar_bg);
        for stage in Stage::ALL {
            let active = stage == self.stage;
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
                        stage.label(),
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

    pub(super) fn stage_m5_items(&self) -> Vec<StageItem> {
        catalog!(
            self;
            ListView, "List", @view self.layouts.list_view.view_with(
                    self.theme,
                    self.scale,
                    VIRTUAL_SIZE,
                    |index| format!("Row {}", self.order.get(index).copied().unwrap_or(index)),
                    |part| self.part_tag(Slot::ListView, part),
                ) => ("Rows: {VIRTUAL_ROWS}, Selected: {}, Focus: {:?}", self.layouts.list_view.selection.selected().len(), self.layouts.list_view.focused);
            TreeView, "Tree", @view self.layouts.tree_view.view_with(
                    self.theme,
                    self.scale,
                    VIRTUAL_SIZE,
                    |id| format!("Node {id}"),
                    |part| self.part_tag(Slot::TreeView, part),
                ) => ("Visible: {}, Expanded: {}, Selected: {}, Focus: {:?}", self.layouts.tree_view.rows.len(), self.layouts.tree_view.expanded.len(), self.layouts.tree_view.selection.selected().len(), self.layouts.tree_view.focused);
            VirtualTable, "Table", @view self.layouts.big_table.view_with(
                    self.theme,
                    self.scale,
                    VIRTUAL_SIZE[1],
                    &["Name".to_string(), "Value".to_string()],
                    &self.layouts.big_cells,
                    |part| self.part_tag(Slot::VirtualTable, part),
                ) => ("Rows: {TABLE_ROWS}, Selected: {}", self.layouts.big_table.selection.selected().len());
            Dropzone, "Dropzone", self.dropzone => ("Dropped: {}, Last: {}", self.dropped.len(), self.dropped.last().map_or("-", String::as_str));
        )
    }

    pub(super) fn cards(&self, columns: usize, card_w: f32) -> View {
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
                let card = View::column()
                    .width(card_w)
                    .pad_all(16.0)
                    .gap(10.0)
                    .fill(card_bg)
                    .border(1.0, card_border)
                    .radius(8.0);
                let widget = self.scrolled(slot, widget);
                let (card, widget) = self.target_card(slot, card, widget);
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

    pub(super) fn footer(lw: f32, lh: f32, bg: [f32; 4], text: [f32; 4]) -> View {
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
}
