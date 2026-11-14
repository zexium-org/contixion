//! 全 39 ウィジェットを一覧・操作できるギャラリー例。
//! `cargo run -p contixion --example gallery --features gpu,platform`

use contixion::core::Reducer;
use contixion::gpu::{Gpu, Presenter, Renderer};
use contixion::layout::{Tree, compute};
use contixion::platform::accesskit::{
    ActionRequest, Node, NodeId, Role, TreeId, TreeInfo, TreeUpdate,
};
use contixion::platform::{Handler, Input, Key, PointerButton, Waker, Window, WindowConfig, run};
use contixion::text::{FontSystem, Scene, Shaper, TextStyle};
use contixion::tokens::{Scale, Theme};
use contixion::widgets::accordion::AccordionItem;
use contixion::widgets::menu::MenuItemData;
use contixion::widgets::view::{self, Measure};
use contixion::widgets::{
    Accordion, AccordionAction, AccordionState, ActionButton, ActionButtonAction,
    ActionButtonState, AvatarState, BadgeState, BreadcrumbItem, BreadcrumbsState, Button,
    ButtonAction, ButtonState, Card, CardAction, CardState, Checkbox, CheckboxAction,
    CheckboxState, ColorAreaState, ColorFieldState, ColorSlider, ColorSliderAction,
    ColorSliderState, ColorWheel, ColorWheelAction, ColorWheelState, ComboboxState, DialogState,
    DividerState, FieldLabelState, HelpTextState, IconState, LinkState, MenuState, NumberField,
    NumberFieldAction, NumberFieldState, OverlayState, PickerState, Popover, PopoverAction,
    PopoverState, ProgressBar, ProgressBarAction, ProgressBarState, ProgressCircle,
    ProgressCircleAction, ProgressCircleState, RadioState, SearchState, SidenavItem, SidenavState,
    Slider, SliderAction, SliderState, SplitViewState, StatusLightState, Swatch, SwatchAction,
    SwatchGroupItem, SwatchGroupState, SwatchState, Switch, SwitchAction, SwitchState, TabItem,
    TableState, Tabs, TabsAction, TabsState, TextFieldState, TextRun, Toast, ToastAction,
    ToastState, Tooltip, TooltipAction, TooltipState, TopNavItem, TopNavState, TrayState, View,
};
use std::cell::RefCell;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Stage {
    W1,
    W2,
    W3,
    W4,
    W5,
}

impl Stage {
    const fn next(self) -> Self {
        match self {
            Self::W1 => Self::W2,
            Self::W2 => Self::W3,
            Self::W3 => Self::W4,
            Self::W4 => Self::W5,
            Self::W5 => Self::W1,
        }
    }

    const fn prev(self) -> Self {
        match self {
            Self::W1 => Self::W5,
            Self::W2 => Self::W1,
            Self::W3 => Self::W2,
            Self::W4 => Self::W3,
            Self::W5 => Self::W4,
        }
    }
}

struct GalleryApp {
    stage: Stage,
    theme: Theme,
    scale: Scale,
    fonts: FontSystem,
    shaper: Shaper,
    scene: Scene,
    gpu: Option<(Renderer, Presenter)>,
    pointer: [f32; 2],
    row_offset: usize,

    button: ButtonState,
    action_button: ActionButtonState,
    icon: IconState,
    divider: DividerState,
    link: LinkState,
    status_light: StatusLightState,
    badge: BadgeState,
    progress_bar: ProgressBarState,
    progress_circle: ProgressCircleState,

    text_field: TextFieldState,
    checkbox: CheckboxState,
    radio: RadioState,
    switch: SwitchState,
    slider: SliderState,
    number_field: NumberFieldState,
    search: SearchState,
    field_label: FieldLabelState,
    help_text: HelpTextState,

    overlay: OverlayState,
    popover: PopoverState,
    tooltip: TooltipState,
    menu: MenuState,
    picker: PickerState,
    combobox: ComboboxState,
    dialog: DialogState,
    toast: ToastState,
    tray: TrayState,

    accordion: AccordionState,
    avatar: AvatarState,
    breadcrumbs: BreadcrumbsState,
    card: CardState,
    sidenav: SidenavState,
    split_view: SplitViewState,
    table: TableState,
    tabs: TabsState,
    top_nav: TopNavState,

    color_area: ColorAreaState,
    color_slider: ColorSliderState,
    color_wheel: ColorWheelState,
    color_field: ColorFieldState,
    swatch: SwatchState,
    swatch_group: SwatchGroupState,
}

type StageItem = (&'static str, &'static str, String, View);

impl GalleryApp {
    fn new() -> Self {
        let mut app = Self::build();
        app.popover.open = true;
        app.tooltip.open = true;
        app.dialog.open = true;
        app.dialog.dismissable = true;
        app.toast.open = true;
        app.tray.open = true;
        app.overlay.open = true;
        for (i, label) in ["Cut", "Copy", "Paste"].into_iter().enumerate() {
            app.menu.items.push(MenuItemData {
                label: label.into(),
                disabled: false,
                selected: i == 1,
            });
        }
        app.picker.selected_value = Some("Option 1".into());
        app.combobox.value = "Spectrum".into();
        app.avatar.alt_text = "Adobe Spectrum".into();
        app.accordion.open_indexes = vec![0];
        app.sidenav.selected_index = Some(0);
        app.top_nav.selected_index = Some(0);
        app.slider.value = 40.0;
        app.table.row_count = 4;
        app.table.selected_rows = vec![1];
        app.swatch_group.selected = Some("#e00".into());
        app.color_field.value = "#3366ff".into();
        app.color_slider.value = 0.3;
        app.color_area.x = 0.6;
        app.color_area.y = 0.4;
        app.color_wheel.hue = 120.0;
        app
    }

    const fn set_stage(&mut self, stage: Stage) {
        self.stage = stage;
        self.row_offset = 0;
    }

    fn build() -> Self {
        let mut accordion = AccordionState::new();
        accordion
            .items
            .push(AccordionItem::new("Section 1", "Content"));
        accordion
            .items
            .push(AccordionItem::new("Section 2", "Content"));

        let mut breadcrumbs = BreadcrumbsState::new();
        breadcrumbs.items.push(BreadcrumbItem::new("Home"));
        breadcrumbs.items.push(BreadcrumbItem::new("Components"));

        let mut sidenav = SidenavState::new();
        sidenav.items.push(SidenavItem::new("Dashboard", "dash"));
        sidenav.items.push(SidenavItem::new("Settings", "set"));

        let mut tabs = TabsState::new();
        tabs.items.push(TabItem::new("Tab 1"));
        tabs.items.push(TabItem::new("Tab 2"));

        let mut top_nav = TopNavState::new();
        top_nav.items.push(TopNavItem::new("Home"));
        top_nav.items.push(TopNavItem::new("Docs"));

        let mut swatch_group = SwatchGroupState::new();
        swatch_group
            .items
            .push(SwatchGroupItem::new("#e00", [0.9, 0.1, 0.1, 1.0]));
        swatch_group
            .items
            .push(SwatchGroupItem::new("#0b0", [0.1, 0.7, 0.1, 1.0]));
        swatch_group
            .items
            .push(SwatchGroupItem::new("#00e", [0.1, 0.1, 0.9, 1.0]));

        let fonts = FontSystem::system().expect("system fonts");

        Self {
            stage: Stage::W1,
            theme: Theme::Light,
            scale: Scale::Desktop,
            fonts,
            shaper: Shaper::new(),
            scene: Scene::new(2048),
            gpu: None,
            pointer: [0.0, 0.0],
            row_offset: 0,

            button: ButtonState::new("Button"),
            action_button: ActionButtonState::new().with_label("Action"),
            icon: IconState::new("settings"),
            divider: DividerState::new(),
            link: LinkState::new("Spectrum Link", "https://spectrum.adobe.com"),
            status_light: StatusLightState::new("Active System"),
            badge: BadgeState::new("v1.12.6"),
            progress_bar: ProgressBarState::new().with_value(0.65),
            progress_circle: ProgressCircleState::new().with_value(0.4),

            text_field: TextFieldState::new("Contixion UI"),
            checkbox: CheckboxState::new("Enable Notifications"),
            radio: RadioState::new("Option Selected"),
            switch: SwitchState::new("Dark Mode"),
            slider: SliderState::new("Volume"),
            number_field: NumberFieldState::new(Some(42.0)),
            search: SearchState::new("Search widgets..."),
            field_label: FieldLabelState::new("User Name"),
            help_text: HelpTextState::new("Enter 8 or more characters"),

            overlay: OverlayState::new(),
            popover: PopoverState::new(),
            tooltip: TooltipState::new("Tooltip information"),
            menu: MenuState::new(),
            picker: PickerState::new(),
            combobox: ComboboxState::new(),
            dialog: DialogState::new("Modal Dialog"),
            toast: ToastState::new("Action saved successfully!"),
            tray: TrayState::new(),

            accordion,
            avatar: AvatarState::new(),
            breadcrumbs,
            card: CardState::new("Project Card"),
            sidenav,
            split_view: SplitViewState::new(),
            table: TableState::new(10),
            tabs,
            top_nav,

            color_area: ColorAreaState::new(),
            color_slider: ColorSliderState::new(),
            color_wheel: ColorWheelState::new(),
            color_field: ColorFieldState::new(),
            swatch: SwatchState::new([0.2, 0.5, 0.9, 1.0]),
            swatch_group,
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

    fn header(&self, lw: f32, header_bg: [f32; 4], text: [f32; 4]) -> View {
        let tab_w = (lw - 40.0) / 5.0;
        let mut header = View::row()
            .size(lw, 60.0)
            .pad(20.0, 10.0, 20.0, 10.0)
            .fill(header_bg);
        for (i, label) in [
            "W1: 基本",
            "W2: フォーム",
            "W3: オーバーレイ",
            "W4: ナビゲーション",
            "W5: カラー",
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
                        match self.theme {
                            Theme::Light => [0.23, 0.45, 0.95, 1.0],
                            Theme::Dark => [0.28, 0.52, 1.0, 1.0],
                        }
                    } else {
                        view::CLEAR
                    })
                    .align_center()
                    .justify_center()
                    .with(View::text(
                        label,
                        13.0,
                        if active { 700.0 } else { 500.0 },
                        if active { [1.0; 4] } else { text },
                    )),
            );
        }
        header
    }

    fn compose(&mut self, [win_w, win_h]: [u32; 2], sf: f32) -> Option<Tree> {
        let (lw, lh) = (u32_f32(win_w) / sf, u32_f32(win_h) / sf);
        let Palette {
            bg,
            header_bg,
            footer_bg,
            card_bg,
            card_border,
            text,
            sub,
        } = Palette::of(self.theme);

        let header = self.header(lw, header_bg, text);

        let columns = f32_usize(((lw - 48.0 + 16.0) / (360.0 + 16.0)).floor()).max(1);
        let card_w = 16.0f32.mul_add(-usize_f32(columns - 1), lw - 48.0) / usize_f32(columns);
        let items = self.current_stage_items();
        let mut content = View::column().pad(24.0, 76.0, 24.0, 0.0).gap(16.0);
        for chunk in items.chunks(columns).skip(self.row_offset) {
            content = content.with(View::row().gap(16.0).stretch().with_all(
                chunk.iter().cloned().map(|(name, role, info, widget)| {
                    View::column()
                        .width(card_w)
                        .pad_all(16.0)
                        .gap(10.0)
                        .fill(card_bg)
                        .border(1.0, card_border)
                        .radius(8.0)
                        .with(View::text(name, 15.0, 700.0, text))
                        .with(View::text(
                            format!("Role: {role} | {info}"),
                            11.0,
                            400.0,
                            sub,
                        ))
                        .with(View::row().pad_y(8.0).with(widget))
                }),
            ));
        }

        let footer = View::row()
            .size(lw, 40.0)
            .at(0.0, lh - 40.0)
            .pad_x(20.0)
            .align_center()
            .fill(footer_bg)
            .with(View::text(
                "Keys: [1..5] / [Left/Right]: 段階切替 | [J/K]: 行送り | [T]: Theme (Light/Dark) | [Click]: 各ウィジェット状態トグル",
                12.0,
                500.0,
                sub,
            ));

        let page = View::boxed()
            .size(lw, lh)
            .fill(bg)
            .with(content)
            .with(header)
            .with(footer)
            .scaled(sf);

        let typesetter = RefCell::new((&mut self.fonts, &mut self.shaper));
        let measure = |run: &TextRun| -> [f32; 2] {
            let mut guard = typesetter.borrow_mut();
            let (fonts, shaper) = &mut *guard;
            let style = TextStyle {
                size: run.size,
                weight: run.weight,
            };
            shaper
                .shape(fonts, &run.text, &style)
                .map_or([0.0, run.size * 1.3], |l| [l.width, l.ascent + l.descent])
        };
        let measure: Measure<'_> = &measure;
        let (tree, placed, _) = page.build(measure).ok()?;
        let layout = compute(&tree, [u32_f32(win_w), u32_f32(win_h)]);

        self.scene.clear();
        let clip = [0.0, 0.0, u32_f32(win_w), u32_f32(win_h)];
        let (fonts, shaper) = typesetter.into_inner();
        for p in &placed {
            let style = TextStyle {
                size: p.run.size,
                weight: p.run.weight,
            };
            let Ok(line) = shaper.shape(fonts, &p.run.text, &style) else {
                continue;
            };
            let index = tree.index(p.node);
            let r = layout.rects[index];
            let baseline = r.y + (r.height - (line.ascent + line.descent)) / 2.0 + line.ascent;
            let _ = self.scene.push_line(
                fonts,
                &line,
                [r.x, baseline],
                p.run.color,
                clip,
                u32::try_from(index).expect("ノード添字は u32 の範囲内"),
            );
        }

        Some(tree)
    }

    fn frame(&mut self, window: &Window) {
        let size = window.size();
        let Some(tree) = self.compose(size, f64_f32(window.scale_factor())) else {
            return;
        };
        let Some((renderer, presenter)) = &mut self.gpu else {
            return;
        };
        renderer.load_with_text(&tree, size, Some(&self.scene));
        let _submission = renderer.draw();
        presenter.present(renderer);
    }

    fn current_stage_items(&self) -> Vec<StageItem> {
        match self.stage {
            Stage::W1 => self.stage_w1_items(),
            Stage::W2 => self.stage_w2_items(),
            Stage::W3 => self.stage_w3_items(),
            Stage::W4 => self.stage_w4_items(),
            Stage::W5 => self.stage_w5_items(),
        }
    }

    fn stage_w1_items(&self) -> Vec<StageItem> {
        vec![
            (
                "Button",
                "Button",
                format!("H: {:.0}px", self.button.height(self.scale)),
                self.button.view(self.theme, self.scale),
            ),
            (
                "ActionButton",
                "Button",
                format!("H: {:.0}px", self.action_button.height(self.scale)),
                self.action_button.view(self.theme, self.scale),
            ),
            (
                "Icon",
                "Image",
                format!("Dim: {:.0}px", self.icon.dimension(self.scale)),
                self.icon.view(self.theme, self.scale),
            ),
            (
                "Divider",
                "Splitter",
                format!("Thick: {:.0}px", self.divider.thickness(self.scale)),
                self.divider.view(self.theme, self.scale),
            ),
            (
                "Link",
                "Link",
                format!("href: {}", self.link.href),
                self.link.view(self.theme, self.scale),
            ),
            (
                "StatusLight",
                "Status",
                format!("Variant: {:?}", self.status_light.variant),
                self.status_light.view(self.theme, self.scale),
            ),
            (
                "Badge",
                "Status",
                format!("Variant: {:?}", self.badge.variant),
                self.badge.view(self.theme, self.scale),
            ),
            (
                "ProgressBar",
                "ProgressBar",
                format!(
                    "Val: {:.0}%",
                    self.progress_bar.value.unwrap_or(0.0) * 100.0
                ),
                self.progress_bar.view(self.theme, self.scale),
            ),
            (
                "ProgressCircle",
                "ProgressBar",
                format!(
                    "Val: {:.0}%",
                    self.progress_circle.value.unwrap_or(0.0) * 100.0
                ),
                self.progress_circle.view(self.theme, self.scale),
            ),
        ]
    }

    fn stage_w2_items(&self) -> Vec<StageItem> {
        vec![
            (
                "TextField",
                "TextInput",
                format!("Text: {}", self.text_field.input.text),
                self.text_field.view(self.theme, self.scale),
            ),
            (
                "Checkbox",
                "CheckBox",
                format!("Checked: {}", self.checkbox.checked),
                self.checkbox.view(self.theme, self.scale),
            ),
            (
                "Radio",
                "RadioButton",
                format!("Checked: {}", self.radio.checked),
                self.radio.view(self.theme, self.scale),
            ),
            (
                "Switch",
                "Switch",
                format!("Checked: {}", self.switch.checked),
                self.switch.view(self.theme, self.scale),
            ),
            (
                "Slider",
                "Slider",
                format!("Val: {:.1}", self.slider.value),
                self.slider.view(self.theme, self.scale),
            ),
            (
                "NumberField",
                "SpinButton",
                format!("Val: {:?}", self.number_field.value),
                self.number_field.view(self.theme, self.scale),
            ),
            (
                "Search",
                "TextInput",
                format!("Text: {}", self.search.input.text),
                self.search.view(self.theme, self.scale),
            ),
            (
                "FieldLabel",
                "Label",
                format!("label: {}", self.field_label.label),
                self.field_label.view(self.theme, self.scale),
            ),
            (
                "HelpText",
                "Label",
                format!("variant: {:?}", self.help_text.variant),
                self.help_text.view(self.theme, self.scale),
            ),
        ]
    }

    fn stage_w3_items(&self) -> Vec<StageItem> {
        vec![
            (
                "Overlay",
                "Window",
                format!("Open: {}", self.overlay.open),
                self.overlay.view(self.theme, self.scale),
            ),
            (
                "Popover",
                "Group",
                format!("Open: {}", self.popover.open),
                self.popover
                    .view_with(self.theme, self.scale, vec![self.body("Popover content")]),
            ),
            (
                "Tooltip",
                "Tooltip",
                format!("Open: {}", self.tooltip.open),
                self.tooltip.view(self.theme, self.scale),
            ),
            (
                "Menu",
                "Menu",
                format!("items: {}", self.menu.items.len()),
                self.menu.view(self.theme, self.scale),
            ),
            (
                "Picker",
                "ComboBox",
                format!("Selected: {:?}", self.picker.selected_value),
                self.picker.view(self.theme, self.scale),
            ),
            (
                "Combobox",
                "ComboBox",
                format!("Val: {}", self.combobox.value),
                self.combobox.view(self.theme, self.scale),
            ),
            (
                "Dialog",
                "Dialog",
                format!("Open: {}", self.dialog.open),
                self.dialog
                    .view_with(self.theme, self.scale, vec![self.body("Dialog body text")]),
            ),
            (
                "Toast",
                "Alert",
                format!("Open: {}", self.toast.open),
                self.toast.view(self.theme, self.scale),
            ),
            (
                "Tray",
                "Dialog",
                format!("Open: {}", self.tray.open),
                self.tray
                    .view_with(self.theme, self.scale, vec![self.body("Tray content")]),
            ),
        ]
    }

    fn stage_w4_items(&self) -> Vec<StageItem> {
        vec![
            (
                "Accordion",
                "Region",
                format!("Items: {}", self.accordion.items.len()),
                self.accordion.view(self.theme, self.scale),
            ),
            (
                "Avatar",
                "Image",
                format!("Dim: {:.0}px", self.avatar.dimension(self.scale)),
                self.avatar.view(self.theme, self.scale),
            ),
            (
                "Breadcrumbs",
                "Navigation",
                format!("Height: {:.0}px", self.breadcrumbs.height(self.scale)),
                self.breadcrumbs.view(self.theme, self.scale),
            ),
            (
                "Card",
                "Group",
                format!("Selected: {}", self.card.selected),
                self.card.view_with(
                    self.theme,
                    self.scale,
                    vec![view::disc(48.0, view::gray(200, self.theme, self.scale))],
                ),
            ),
            (
                "Sidenav",
                "Navigation",
                format!("Items: {}", self.sidenav.items.len()),
                self.sidenav.view(self.theme, self.scale),
            ),
            (
                "SplitView",
                "Splitter",
                format!("Pos: {:.2}", self.split_view.position),
                self.split_view.view_with(
                    self.theme,
                    self.scale,
                    vec![self.body("Pane 1"), self.body("Pane 2")],
                ),
            ),
            (
                "Table",
                "Table",
                format!("Rows: {}", self.table.row_count),
                self.table.view_with(
                    self.theme,
                    self.scale,
                    &["Name".to_string(), "Type".to_string()],
                    &[
                        vec!["Item 1".to_string(), "Value".to_string()],
                        vec!["Item 2".to_string(), "Value".to_string()],
                        vec!["Item 3".to_string(), "Value".to_string()],
                        vec!["Item 4".to_string(), "Value".to_string()],
                    ],
                ),
            ),
            (
                "Tabs",
                "TabList",
                format!("Selected: {}", self.tabs.selected_index),
                self.tabs.view(self.theme, self.scale),
            ),
            (
                "TopNav",
                "Navigation",
                format!("items: {}", self.top_nav.items.len()),
                self.top_nav.view(self.theme, self.scale),
            ),
        ]
    }

    fn stage_w5_items(&self) -> Vec<StageItem> {
        vec![
            (
                "ColorArea",
                "Group",
                format!("X: {:.2}, Y: {:.2}", self.color_area.x, self.color_area.y),
                self.color_area
                    .view_with_hue(self.theme, self.scale, self.color_wheel.hue),
            ),
            (
                "ColorSlider",
                "Slider",
                format!("Val: {:.2}", self.color_slider.value),
                self.color_slider.view(self.theme, self.scale),
            ),
            (
                "ColorWheel",
                "Slider",
                format!("Hue: {:.0}°", self.color_wheel.hue),
                self.color_wheel.view(self.theme, self.scale),
            ),
            (
                "ColorField",
                "TextInput",
                format!("Val: {}", self.color_field.value),
                self.color_field.view(self.theme, self.scale),
            ),
            (
                "Swatch",
                "Button",
                format!("Selected: {}", self.swatch.selected),
                self.swatch.view(self.theme, self.scale),
            ),
            (
                "SwatchGroup",
                "Group",
                format!("Items: {}", self.swatch_group.items.len()),
                self.swatch_group.view(self.theme, self.scale),
            ),
        ]
    }

    fn on_click(&mut self, _x: f32, _y: f32) {
        match self.stage {
            Stage::W1 => {
                Button.reduce(&mut self.button, ButtonAction::Click);
                ActionButton.reduce(&mut self.action_button, ActionButtonAction::ToggleSelected);
                let next_prog = (self.progress_bar.value.unwrap_or(0.0) + 0.1).rem_euclid(1.0);
                ProgressBar.reduce(
                    &mut self.progress_bar,
                    ProgressBarAction::SetValue(Some(next_prog)),
                );
                ProgressCircle.reduce(
                    &mut self.progress_circle,
                    ProgressCircleAction::SetValue(Some(next_prog)),
                );
            }
            Stage::W2 => {
                Checkbox.reduce(&mut self.checkbox, CheckboxAction::Toggle);
                Switch.reduce(&mut self.switch, SwitchAction::Toggle);
                Slider.reduce(&mut self.slider, SliderAction::StepUp);
                NumberField.reduce(&mut self.number_field, NumberFieldAction::StepUp);
            }
            Stage::W3 => {
                Popover.reduce(&mut self.popover, PopoverAction::Toggle);
                Tooltip.reduce(&mut self.tooltip, TooltipAction::Toggle);
                Toast.reduce(&mut self.toast, ToastAction::Close);
            }
            Stage::W4 => {
                Card.reduce(&mut self.card, CardAction::ToggleSelected);
                Accordion.reduce(&mut self.accordion, AccordionAction::Toggle(0));
                let next_tab = (self.tabs.selected_index + 1) % 2;
                Tabs.reduce(&mut self.tabs, TabsAction::SelectTab(next_tab));
            }
            Stage::W5 => {
                Swatch.reduce(&mut self.swatch, SwatchAction::ToggleSelected);
                let next_hue = (self.color_wheel.hue + 45.0).rem_euclid(360.0);
                ColorWheel.reduce(&mut self.color_wheel, ColorWheelAction::SetHue(next_hue));
                let next_sl = (self.color_slider.value + 0.15).rem_euclid(1.0);
                ColorSlider.reduce(&mut self.color_slider, ColorSliderAction::SetValue(next_sl));
            }
        }
    }
}

impl Handler for GalleryApp {
    fn ready(&mut self, window: &Window) {
        match pollster::block_on(Gpu::request_with_surface(window.clone(), window.size())) {
            Ok((gpu, presenter)) => {
                self.gpu = Some((Renderer::new(gpu.device, gpu.queue), presenter));
            }
            Err(e) => eprintln!("gpu init error: {e}"),
        }
    }

    fn wake(&mut self, _window: &Window) {}

    fn redraw(&mut self, window: &Window) {
        self.frame(window);
    }

    fn accessibility_tree(&mut self) -> TreeUpdate {
        let root = NodeId(0);
        let mut window = Node::new(Role::Window);
        window.set_label("contixion Gallery");
        TreeUpdate {
            nodes: vec![(root, window)],
            tree: Some(TreeInfo::new(root)),
            tree_id: TreeId::ROOT,
            focus: root,
        }
    }

    fn access_action(&mut self, _window: &Window, _request: ActionRequest) {}

    fn input(&mut self, window: &Window, input: Input) {
        match input {
            Input::Resized { width, height } => {
                if let Some((_, presenter)) = &mut self.gpu {
                    presenter.resize([width, height]);
                }
            }
            Input::PointerMoved { x, y } => {
                self.pointer = [x, y];
            }
            Input::PointerButton {
                button: PointerButton::Primary,
                pressed: true,
                ..
            } => {
                let [x, y] = self.pointer;
                let sf = f64_f32(window.scale_factor());
                if y <= 60.0 * sf {
                    let [win_w, _] = window.size();
                    let tab_w = 40.0f32.mul_add(-sf, u32_f32(win_w)) / 5.0;
                    if x >= 20.0 * sf && x < 20.0f32.mul_add(sf, tab_w * 5.0) {
                        let idx = f32_usize(20.0f32.mul_add(-sf, x) / tab_w);
                        self.set_stage(match idx {
                            0 => Stage::W1,
                            1 => Stage::W2,
                            2 => Stage::W3,
                            3 => Stage::W4,
                            _ => Stage::W5,
                        });
                    }
                } else {
                    self.on_click(x, y);
                }
            }
            Input::Key { key, modifiers: _ } => match key {
                Key::Character(c) => match c {
                    '1' => self.set_stage(Stage::W1),
                    '2' => self.set_stage(Stage::W2),
                    '3' => self.set_stage(Stage::W3),
                    '4' => self.set_stage(Stage::W4),
                    '5' => self.set_stage(Stage::W5),
                    'j' => self.row_offset += 1,
                    'k' => self.row_offset = self.row_offset.saturating_sub(1),
                    't' | 'T' => {
                        self.theme = match self.theme {
                            Theme::Light => Theme::Dark,
                            Theme::Dark => Theme::Light,
                        };
                    }
                    _ => {}
                },
                Key::ArrowRight => self.set_stage(self.stage.next()),
                Key::ArrowLeft => self.set_stage(self.stage.prev()),
                _ => {}
            },
            _ => {}
        }
        window.request_redraw();
    }
}

fn main() {
    let config = WindowConfig {
        title: "contixion - All Widgets Showcase Gallery".to_string(),
        size: [1080, 720],
    };
    let _ = run(config, |_waker: Waker| GalleryApp::new());
}

struct Palette {
    bg: [f32; 4],
    header_bg: [f32; 4],
    footer_bg: [f32; 4],
    card_bg: [f32; 4],
    card_border: [f32; 4],
    text: [f32; 4],
    sub: [f32; 4],
}

impl Palette {
    const fn of(theme: Theme) -> Self {
        match theme {
            Theme::Light => Self {
                bg: [0.96, 0.96, 0.97, 1.0],
                header_bg: [0.92, 0.93, 0.95, 1.0],
                footer_bg: [0.90, 0.91, 0.93, 1.0],
                card_bg: [1.0, 1.0, 1.0, 1.0],
                card_border: [0.85, 0.85, 0.88, 1.0],
                text: [0.1, 0.1, 0.1, 1.0],
                sub: [0.45, 0.45, 0.48, 1.0],
            },
            Theme::Dark => Self {
                bg: [0.12, 0.12, 0.14, 1.0],
                header_bg: [0.15, 0.15, 0.18, 1.0],
                footer_bg: [0.10, 0.10, 0.12, 1.0],
                card_bg: [0.18, 0.18, 0.20, 1.0],
                card_border: [0.28, 0.28, 0.32, 1.0],
                text: [0.92, 0.92, 0.92, 1.0],
                sub: [0.65, 0.65, 0.70, 1.0],
            },
        }
    }
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "スケール係数は f32 の精度に収まる"
)]
const fn f64_f32(value: f64) -> f32 {
    value as f32
}

#[expect(
    clippy::cast_precision_loss,
    reason = "ウィンドウ寸法は 2^24 以下で f32 が厳密に表せる"
)]
const fn u32_f32(value: u32) -> f32 {
    value as f32
}

#[expect(
    clippy::cast_precision_loss,
    reason = "要素数は 2^24 以下で f32 が厳密に表せる"
)]
const fn usize_f32(value: usize) -> f32 {
    value as f32
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "`as` の float から整数への変換は飽和し、負値と NaN は 0 になる"
)]
const fn f32_usize(value: f32) -> usize {
    value as usize
}
