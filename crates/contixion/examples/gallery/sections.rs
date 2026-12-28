use super::*;

/// 基本部品 (W1) と指標の見本の状態。
pub(super) struct Basics {
    pub(super) button: ButtonState,
    pub(super) action_button: ActionButtonState,
    pub(super) icon: IconState,
    pub(super) divider: DividerState,
    pub(super) link: LinkState,
    pub(super) status_light: StatusLightState,
    pub(super) badge: BadgeState,
    pub(super) progress_bar: ProgressBarState,
    pub(super) progress_circle: ProgressCircleState,
    pub(super) meter: MeterState,
    pub(super) level_meter: LevelMeterState,
}

impl Basics {
    pub(super) fn new() -> Self {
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
pub(super) struct Forms {
    pub(super) checkbox: CheckboxState,
    pub(super) radio: RadioState,
    pub(super) switch: SwitchState,
    pub(super) slider: SliderState,
    pub(super) range_slider: RangeSliderState,
    pub(super) number_field: NumberFieldState,
    pub(super) search: SearchState,
    pub(super) field_label: FieldLabelState,
    pub(super) help_text: HelpTextState,
}

impl Forms {
    pub(super) fn new() -> Self {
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
pub(super) struct Overlays {
    pub(super) overlay: OverlayState,
    pub(super) popover: PopoverState,
    pub(super) tooltip: TooltipState,
    pub(super) menu: MenuState,
    pub(super) picker: PickerState,
    pub(super) picker_menu: MenuState,
    pub(super) combobox: ComboboxState,
    pub(super) dialog: DialogState,
    pub(super) toast: ToastState,
    pub(super) tray: TrayState,
}

impl Overlays {
    pub(super) fn new() -> Self {
        Self {
            overlay: OverlayState::new(),
            popover: PopoverState::new(),
            tooltip: TooltipState::new("Tooltip information"),
            menu: MenuState::new(),
            picker: PickerState::new(),
            picker_menu: option_menu(&PICKER_OPTIONS),
            combobox: ComboboxState::new(),
            dialog: DialogState::new("Modal Dialog"),
            toast: ToastState::new("Action saved successfully!"),
            tray: TrayState::new(),
        }
    }
}

/// 構造部品 (W4, M5) の見本の状態。
pub(super) struct Layouts {
    pub(super) accordion: AccordionState,
    pub(super) avatar: AvatarState,
    pub(super) breadcrumbs: BreadcrumbsState,
    pub(super) card: CardState,
    pub(super) sidenav: SidenavState,
    pub(super) split_view: SplitViewState,
    pub(super) table: TableState,
    pub(super) list_view: ListViewState,
    pub(super) tree_view: TreeViewState,
    pub(super) big_table: TableState,
    pub(super) big_cells: Vec<Vec<String>>,
    pub(super) tabs: TabsState,
    pub(super) top_nav: TopNavState,
}

impl Layouts {
    pub(super) fn new() -> Self {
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
}

/// 色部品 (W5) の見本の状態。
pub(super) struct Colors {
    pub(super) color_area: ColorAreaState,
    pub(super) color_slider: ColorSliderState,
    pub(super) color_wheel: ColorWheelState,
    pub(super) color_field: ColorFieldState,
    pub(super) swatch: SwatchState,
    pub(super) swatch_group: SwatchGroupState,
}

impl Colors {
    pub(super) fn new() -> Self {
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
pub(super) struct Groups {
    pub(super) action_group: ActionGroupState,
    pub(super) toggle_group: ActionGroupState,
    pub(super) action_button_group: ActionGroupState,
    pub(super) button_group: ButtonGroupState,
    pub(super) action_bar: ActionBarState,
    pub(super) close_button: CloseButtonState,
}

impl Groups {
    pub(super) fn new() -> Self {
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
