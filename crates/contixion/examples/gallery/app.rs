use super::*;

pub(super) struct GalleryApp {
    pub(super) gallery_search: SearchState,
    pub(super) last_query: String,
    pub(super) nav_category: Option<Category>,
    pub(super) theme: Theme,
    pub(super) scale: Scale,
    pub(super) chrome: Chrome,
    pub(super) ui: Ui<Slot>,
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
    /// `(slot, title, description, view)` entries from `state => (format)`; `@view expr` overrides
    /// the view.
    pub(super) dropped: Vec<String>,
    pub(super) order: Vec<usize>,

    pub(super) text_field: TextFieldState,
    pub(super) text_area: TextAreaState,
    pub(super) inputs: InputSamples,
    pub(super) forms: Forms,

    pub(super) overlays: Overlays,

    pub(super) layouts: Layouts,

    pub(super) colors: Colors,
}

contixion::editor_fields!(GalleryApp, editing, chrome, scale);

pub(super) type StageItem = (Slot, Category, &'static str, &'static str, String, View);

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
    GallerySearch => gallery_search [Text, Ime],
    AlertBanner,
    AlertDialog,
    InlineAlert,
    ContextualHelp,
    Coachmark,
    CoachIndicator,
    IllustratedMessage,
    NotificationBadge,
    Body,
    Heading,
    Title,
    Detail,
    Code,
    Thumbnail,
    Asset,
    AvatarGroup,
    UserCard,
    CardHorizontal,
    CollectionCard,
    Steplist,
    StackItem,
    Calendar => inputs.calendar [Keys],
    DateField => inputs.date_field [Text],
    DatePicker => inputs.date_picker [Text],
    TimeField => inputs.time_field [Text],
    SegmentedField => inputs.segmented_field [Keys],
    CheckboxGroup => inputs.checkbox_group [Keys],
    RadioGroup => inputs.radio_group [Keys],
    Rating => inputs.rating [Keys],
    SegmentedControl => inputs.segmented_control [Keys],
    SelectBox => inputs.select_box [Keys],
    SelectBoxGroup => inputs.select_box_group [Keys],
    TagField => inputs.tag_field [Text, Ime],
    Tags => inputs.tags [Keys],
    TagGroup => inputs.tag_group [Keys],
    FieldGroup => inputs.field_group,
    FormItem => inputs.form_item,
    Field => inputs.field,
    InfieldButton => inputs.infield_button [Keys],
    InFieldProgressCircle => inputs.in_field_progress,
    Disclosure => inputs.disclosure [Keys],
    TextInput,
    ColorControl,
    ColorHandle,
    ColorLoupe,
    OpacityCheckerboard,
    BarPanel,
    StandardPanel,
    BottomNavigationAndroid,
    FloatingActionButton,
    ScrollZoomBar,
    Modal,
    Underlay,
    OverlayStack,
    TakeoverDialog,
    HeadingActions,
    HeadingInputs,
    HeadingColor,
    HeadingNavigation,
    HeadingCollections,
    HeadingOverlays,
    HeadingStatus,
    HeadingTypography,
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
        app.gallery_search.placeholder = Some("Search components".into());
        app.text_area = TextAreaState::new(
            "\u{65e5}\u{672c}\u{8a9e}\u{306e}\u{6298}\u{308a}\u{8fd4}\u{3057}\u{3092}\u{78ba}\u{8a8d}\u{3059}\u{308b}\u{9577}\u{3044}\u{6587}\u{7ae0}\u{3067}\u{3059}\u{3002}\u{5909}\u{63db}\u{4e2d}\u{306e}\u{6587}\u{5b57}\u{3082}\u{884c}\u{5185}\u{306b}\u{8868}\u{793a}\u{3055}\u{308c}\u{307e}\u{3059}\u{3002}\nSecond line with English words that wrap at word boundaries.\n\nالسطر الرابع",
        )
        .with_label("Notes");
        app.text_area.placeholder = "Notes".into();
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

    pub(super) fn jump_to(&mut self, category: Category) {
        self.nav_category = Some(category);
        if !self.gallery_search.input.text.is_empty() {
            self.gallery_search = SearchState::new("");
            self.last_query.clear();
            self.scroll_page_to_top();
            return;
        }
        if let Some(rect) = self.ui.anchor_of(category.heading_slot(), None) {
            let delta = rect[1] - (TOOLBAR_H + 8.0);
            let target = (self.scroll.offset[1] + delta).max(0.0);
            self.scroll_page(ScrollViewAction::ScrollTo([0.0, target]));
        }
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
            .with_body("OS files or list rows")
            .with_accepts([FILES, ROW_KIND])
    }

    pub(super) fn build(fonts: FontSystem) -> Self {
        Self {
            gallery_search: SearchState::new(""),
            last_query: String::new(),
            nav_category: None,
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
            text_area: TextAreaState::new(""),
            inputs: InputSamples::new(),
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
}
