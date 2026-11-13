//! 全 39 ウィジェットを一覧・操作できるギャラリー例。
//! `cargo run -p contixion --example gallery --features gpu,platform`

use contixion::core::Reducer;
use contixion::gpu::{Gpu, Presenter, Renderer};
use contixion::layout::{LayoutNode, Paint, TreeBuilder};
use contixion::platform::accesskit::{
    ActionRequest, Node, NodeId, Role, TreeId, TreeInfo, TreeUpdate,
};
use contixion::platform::{Handler, Input, Key, PointerButton, Waker, Window, WindowConfig, run};
use contixion::text::{FontSystem, Scene, Shaper, TextStyle};
use contixion::tokens::{Scale, Theme};
use contixion::widgets::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Stage {
    W1,
    W2,
    W3,
    W4,
    W5,
}

impl Stage {
    fn next(self) -> Self {
        match self {
            Self::W1 => Self::W2,
            Self::W2 => Self::W3,
            Self::W3 => Self::W4,
            Self::W4 => Self::W5,
            Self::W5 => Self::W1,
        }
    }

    fn prev(self) -> Self {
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

    // W1 States
    button: ButtonState,
    action_button: ActionButtonState,
    icon: IconState,
    divider: DividerState,
    link: LinkState,
    status_light: StatusLightState,
    badge: BadgeState,
    progress_bar: ProgressBarState,
    progress_circle: ProgressCircleState,

    // W2 States
    text_field: TextFieldState,
    checkbox: CheckboxState,
    radio: RadioState,
    switch: SwitchState,
    slider: SliderState,
    number_field: NumberFieldState,
    search: SearchState,
    field_label: FieldLabelState,
    help_text: HelpTextState,

    // W3 States
    overlay: OverlayState,
    popover: PopoverState,
    tooltip: TooltipState,
    menu: MenuState,
    picker: PickerState,
    combobox: ComboboxState,
    dialog: DialogState,
    toast: ToastState,
    tray: TrayState,

    // W4 States
    accordion: AccordionState,
    avatar: AvatarState,
    breadcrumbs: BreadcrumbsState,
    card: CardState,
    sidenav: SidenavState,
    split_view: SplitViewState,
    table: TableState,
    tabs: TabsState,
    top_nav: TopNavState,

    // W5 States
    color_area: ColorAreaState,
    color_slider: ColorSliderState,
    color_wheel: ColorWheelState,
    color_field: ColorFieldState,
    swatch: SwatchState,
    swatch_group: SwatchGroupState,
}

impl GalleryApp {
    fn new() -> Self {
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

    fn frame(&mut self, window: &Window) {
        let sf = window.scale_factor() as f32;
        let [win_w, win_h] = window.size();
        let bg_color = match self.theme {
            Theme::Light => [0.96, 0.96, 0.97, 1.0],
            Theme::Dark => [0.12, 0.12, 0.14, 1.0],
        };
        let card_bg = match self.theme {
            Theme::Light => [1.0, 1.0, 1.0, 1.0],
            Theme::Dark => [0.18, 0.18, 0.20, 1.0],
        };
        let card_border = match self.theme {
            Theme::Light => [0.85, 0.85, 0.88, 1.0],
            Theme::Dark => [0.28, 0.28, 0.32, 1.0],
        };
        let text_color = match self.theme {
            Theme::Light => [0.1, 0.1, 0.1, 1.0],
            Theme::Dark => [0.92, 0.92, 0.92, 1.0],
        };
        let sub_color = match self.theme {
            Theme::Light => [0.45, 0.45, 0.48, 1.0],
            Theme::Dark => [0.65, 0.65, 0.70, 1.0],
        };

        let mut tree = TreeBuilder::new(LayoutNode::default(), Paint::solid(bg_color));
        let root = tree.root();

        // 1. Header Bar
        let header = tree.add(
            root,
            LayoutNode {
                size: [win_w as f32, 60.0 * sf],
                margin: [0.0, 0.0, 0.0, 0.0],
                ..LayoutNode::default()
            },
            Paint::solid(match self.theme {
                Theme::Light => [0.92, 0.93, 0.95, 1.0],
                Theme::Dark => [0.15, 0.15, 0.18, 1.0],
            }),
        );

        // Stage Tabs (W1..W5)
        let stages = [Stage::W1, Stage::W2, Stage::W3, Stage::W4, Stage::W5];
        let tab_w = (win_w as f32 - 40.0 * sf) / 5.0;
        for (i, &st) in stages.iter().enumerate() {
            let active = st == self.stage;
            let tab_bg = if active {
                match self.theme {
                    Theme::Light => [0.23, 0.45, 0.95, 1.0],
                    Theme::Dark => [0.28, 0.52, 1.0, 1.0],
                }
            } else {
                [0.0, 0.0, 0.0, 0.0]
            };
            tree.add(
                header,
                LayoutNode {
                    size: [tab_w, 40.0 * sf],
                    margin: [20.0 * sf + (i as f32) * tab_w, 10.0 * sf, 0.0, 0.0],
                    ..LayoutNode::default()
                },
                Paint {
                    corner_radius: [6.0 * sf; 4],
                    ..Paint::solid(tab_bg)
                },
            );
        }

        // 2. Main Grid: 9 (or 6) Cards
        let items_data = self.current_stage_items();
        let cols = 3;
        let pad_x = 24.0 * sf;
        let pad_y = 80.0 * sf;
        let gap = 16.0 * sf;
        let card_w = (win_w as f32 - pad_x * 2.0 - gap * (cols - 1) as f32) / cols as f32;
        let card_h = 130.0 * sf;

        for (idx, (_, _, _, preview_color, preview_shape)) in items_data.iter().enumerate() {
            let r = idx / cols;
            let c = idx % cols;
            let x = pad_x + (c as f32) * (card_w + gap);
            let y = pad_y + (r as f32) * (card_h + gap);

            let card = tree.add(
                root,
                LayoutNode {
                    size: [card_w, card_h],
                    margin: [x, y, 0.0, 0.0],
                    border: [1.0 * sf; 4],
                    ..LayoutNode::default()
                },
                Paint {
                    border_color: card_border,
                    corner_radius: [8.0 * sf; 4],
                    ..Paint::solid(card_bg)
                },
            );

            // Inner visual preview block
            let preview_node = match *preview_shape {
                "circle" => Paint {
                    corner_radius: [14.0 * sf; 4],
                    ..Paint::solid(*preview_color)
                },
                "line" => Paint {
                    corner_radius: [1.0 * sf; 4],
                    ..Paint::solid(*preview_color)
                },
                "pill" => Paint {
                    corner_radius: [12.0 * sf; 4],
                    ..Paint::solid(*preview_color)
                },
                _ => Paint {
                    corner_radius: [4.0 * sf; 4],
                    ..Paint::solid(*preview_color)
                },
            };

            let preview_h = if *preview_shape == "line" {
                4.0 * sf
            } else {
                28.0 * sf
            };
            let preview_w = if *preview_shape == "circle" {
                28.0 * sf
            } else {
                120.0 * sf
            };

            tree.add(
                card,
                LayoutNode {
                    size: [preview_w, preview_h],
                    margin: [x + 16.0 * sf, y + 80.0 * sf, 0.0, 0.0],
                    ..LayoutNode::default()
                },
                preview_node,
            );
        }

        // 3. Footer Bar
        let footer_y = (win_h as f32 - 40.0 * sf).max(0.0);
        let footer = tree.add(
            root,
            LayoutNode {
                size: [win_w as f32, 40.0 * sf],
                margin: [0.0, footer_y, 0.0, 0.0],
                ..LayoutNode::default()
            },
            Paint::solid(match self.theme {
                Theme::Light => [0.90, 0.91, 0.93, 1.0],
                Theme::Dark => [0.10, 0.10, 0.12, 1.0],
            }),
        );

        let Ok(built_tree) = tree.build() else {
            return;
        };

        // Text shaping & labels
        self.scene.clear();
        let clip = [0.0, 0.0, win_w as f32, win_h as f32];

        // Header labels
        for (i, &st) in stages.iter().enumerate() {
            let active = st == self.stage;
            let label = match st {
                Stage::W1 => "W1: 基本",
                Stage::W2 => "W2: フォーム",
                Stage::W3 => "W3: オーバーレイ",
                Stage::W4 => "W4: ナビゲーション",
                Stage::W5 => "W5: カラー",
            };
            let style = TextStyle {
                size: 13.0 * sf,
                weight: if active { 700.0 } else { 500.0 },
            };
            if let Ok(line) = self.shaper.shape(&mut self.fonts, label, &style) {
                let tx = 20.0 * sf + (i as f32) * tab_w + (tab_w - line.width) / 2.0;
                let ty = 34.0 * sf;
                let c = if active {
                    [1.0, 1.0, 1.0, 1.0]
                } else {
                    text_color
                };
                let _ = self.scene.push_line(
                    &self.fonts,
                    &line,
                    [tx, ty],
                    c,
                    clip,
                    built_tree.index(header) as u32,
                );
            }
        }

        // Card labels
        for (idx, (name, role_name, token_info, _, _)) in items_data.iter().enumerate() {
            let r = idx / cols;
            let c = idx % cols;
            let x = pad_x + (c as f32) * (card_w + gap);
            let y = pad_y + (r as f32) * (card_h + gap);

            // Title
            let style_title = TextStyle {
                size: 15.0 * sf,
                weight: 700.0,
            };
            if let Ok(line) = self.shaper.shape(&mut self.fonts, name, &style_title) {
                let _ = self.scene.push_line(
                    &self.fonts,
                    &line,
                    [x + 16.0 * sf, y + 26.0 * sf],
                    text_color,
                    clip,
                    0,
                );
            }

            // Subtitle: Role & Token
            let sub = format!("Role: {} | {}", role_name, token_info);
            let style_sub = TextStyle {
                size: 11.0 * sf,
                weight: 400.0,
            };
            if let Ok(line) = self.shaper.shape(&mut self.fonts, &sub, &style_sub) {
                let _ = self.scene.push_line(
                    &self.fonts,
                    &line,
                    [x + 16.0 * sf, y + 46.0 * sf],
                    sub_color,
                    clip,
                    0,
                );
            }
        }

        // Footer instructions
        let help = "Keys: [1..5] / [Arrow Left/Right]: 段階切替 | [T]: Theme (Light/Dark) | [Click]: 各ウィジェット状態トグル";
        let style_help = TextStyle {
            size: 12.0 * sf,
            weight: 500.0,
        };
        if let Ok(line) = self.shaper.shape(&mut self.fonts, help, &style_help) {
            let _ = self.scene.push_line(
                &self.fonts,
                &line,
                [20.0 * sf, footer_y + 25.0 * sf],
                sub_color,
                clip,
                built_tree.index(footer) as u32,
            );
        }

        let Some((renderer, presenter)) = &mut self.gpu else {
            return;
        };
        renderer.load_with_text(&built_tree, [win_w, win_h], Some(&self.scene));
        renderer.draw();
        presenter.present(renderer);
    }

    fn current_stage_items(
        &self,
    ) -> Vec<(&'static str, &'static str, String, [f32; 4], &'static str)> {
        match self.stage {
            Stage::W1 => vec![
                (
                    "Button",
                    "Button",
                    format!("H: {:.0}px", self.button.height(self.scale)),
                    self.button.background_color(self.theme, self.scale),
                    "pill",
                ),
                (
                    "ActionButton",
                    "Button",
                    format!("H: {:.0}px", self.action_button.height(self.scale)),
                    [0.2, 0.4, 0.8, 1.0],
                    "pill",
                ),
                (
                    "Icon",
                    "Image",
                    format!("Dim: {:.0}px", self.icon.dimension(self.scale)),
                    [0.1, 0.6, 0.4, 1.0],
                    "circle",
                ),
                (
                    "Divider",
                    "Splitter",
                    format!("Thick: {:.0}px", self.divider.thickness(self.scale)),
                    [0.6, 0.6, 0.6, 1.0],
                    "line",
                ),
                (
                    "Link",
                    "Link",
                    format!("href: {}", self.link.href),
                    [0.1, 0.4, 0.9, 1.0],
                    "line",
                ),
                (
                    "StatusLight",
                    "Status",
                    format!("Variant: {:?}", self.status_light.variant),
                    self.status_light.dot_color(self.theme, self.scale),
                    "circle",
                ),
                (
                    "Badge",
                    "Status",
                    format!("Variant: {:?}", self.badge.variant),
                    self.badge.background_color(self.theme, self.scale),
                    "pill",
                ),
                (
                    "ProgressBar",
                    "ProgressBar",
                    format!(
                        "Val: {:.0}%",
                        self.progress_bar.value.unwrap_or(0.0) * 100.0
                    ),
                    [0.15, 0.65, 0.95, 1.0],
                    "pill",
                ),
                (
                    "ProgressCircle",
                    "ProgressBar",
                    format!(
                        "Val: {:.0}%",
                        self.progress_circle.value.unwrap_or(0.0) * 100.0
                    ),
                    [0.15, 0.65, 0.95, 1.0],
                    "circle",
                ),
            ],
            Stage::W2 => vec![
                (
                    "TextField",
                    "TextInput",
                    format!("Text: {}", self.text_field.input.text),
                    [0.9, 0.9, 0.9, 1.0],
                    "pill",
                ),
                (
                    "Checkbox",
                    "CheckBox",
                    format!("Checked: {}", self.checkbox.checked),
                    if self.checkbox.checked {
                        [0.2, 0.5, 0.9, 1.0]
                    } else {
                        [0.8, 0.8, 0.8, 1.0]
                    },
                    "rect",
                ),
                (
                    "Radio",
                    "RadioButton",
                    format!("Checked: {}", self.radio.checked),
                    if self.radio.checked {
                        [0.2, 0.5, 0.9, 1.0]
                    } else {
                        [0.8, 0.8, 0.8, 1.0]
                    },
                    "circle",
                ),
                (
                    "Switch",
                    "Switch",
                    format!("Checked: {}", self.switch.checked),
                    if self.switch.checked {
                        [0.1, 0.7, 0.3, 1.0]
                    } else {
                        [0.7, 0.7, 0.7, 1.0]
                    },
                    "pill",
                ),
                (
                    "Slider",
                    "Slider",
                    format!("Val: {:.1}", self.slider.value),
                    [0.2, 0.5, 0.9, 1.0],
                    "pill",
                ),
                (
                    "NumberField",
                    "SpinButton",
                    format!("Val: {:?}", self.number_field.value),
                    [0.85, 0.85, 0.85, 1.0],
                    "pill",
                ),
                (
                    "Search",
                    "TextInput",
                    format!("Text: {}", self.search.input.text),
                    [0.9, 0.9, 0.9, 1.0],
                    "pill",
                ),
                (
                    "FieldLabel",
                    "Label",
                    format!("label: {}", self.field_label.label),
                    [0.3, 0.3, 0.3, 1.0],
                    "line",
                ),
                (
                    "HelpText",
                    "Label",
                    format!("variant: {:?}", self.help_text.variant),
                    [0.5, 0.5, 0.5, 1.0],
                    "line",
                ),
            ],
            Stage::W3 => vec![
                (
                    "Overlay",
                    "Window",
                    format!("Open: {}", self.overlay.open),
                    [0.0, 0.0, 0.0, 0.4],
                    "rect",
                ),
                (
                    "Popover",
                    "Group",
                    format!("Open: {}", self.popover.open),
                    [0.95, 0.95, 0.95, 1.0],
                    "rect",
                ),
                (
                    "Tooltip",
                    "Tooltip",
                    format!("Open: {}", self.tooltip.open),
                    [0.2, 0.2, 0.2, 1.0],
                    "pill",
                ),
                (
                    "Menu",
                    "Menu",
                    format!("items: {}", self.menu.items.len()),
                    [0.9, 0.9, 0.9, 1.0],
                    "rect",
                ),
                (
                    "Picker",
                    "ComboBox",
                    format!("Selected: {:?}", self.picker.selected_value),
                    [0.2, 0.4, 0.8, 1.0],
                    "pill",
                ),
                (
                    "Combobox",
                    "ComboBox",
                    format!("Val: {}", self.combobox.value),
                    [0.9, 0.9, 0.9, 1.0],
                    "pill",
                ),
                (
                    "Dialog",
                    "Dialog",
                    format!("Open: {}", self.dialog.open),
                    [0.98, 0.98, 0.98, 1.0],
                    "rect",
                ),
                (
                    "Toast",
                    "Alert",
                    format!("Open: {}", self.toast.open),
                    [0.15, 0.15, 0.15, 1.0],
                    "pill",
                ),
                (
                    "Tray",
                    "Dialog",
                    format!("Open: {}", self.tray.open),
                    [0.95, 0.95, 0.95, 1.0],
                    "rect",
                ),
            ],
            Stage::W4 => vec![
                (
                    "Accordion",
                    "Region",
                    format!("Items: {}", self.accordion.items.len()),
                    [0.92, 0.92, 0.92, 1.0],
                    "rect",
                ),
                (
                    "Avatar",
                    "Image",
                    format!("Dim: {:.0}px", self.avatar.dimension(self.scale)),
                    [0.4, 0.6, 0.8, 1.0],
                    "circle",
                ),
                (
                    "Breadcrumbs",
                    "Navigation",
                    format!("Height: {:.0}px", self.breadcrumbs.height(self.scale)),
                    [0.5, 0.5, 0.5, 1.0],
                    "line",
                ),
                (
                    "Card",
                    "Group",
                    format!("Selected: {}", self.card.selected),
                    [1.0, 1.0, 1.0, 1.0],
                    "rect",
                ),
                (
                    "Sidenav",
                    "Navigation",
                    format!("Items: {}", self.sidenav.items.len()),
                    [0.9, 0.9, 0.9, 1.0],
                    "rect",
                ),
                (
                    "SplitView",
                    "Splitter",
                    format!("Pos: {:.2}", self.split_view.position),
                    [0.3, 0.5, 0.9, 1.0],
                    "line",
                ),
                (
                    "Table",
                    "Table",
                    format!("Rows: {}", self.table.row_count),
                    [0.85, 0.85, 0.85, 1.0],
                    "rect",
                ),
                (
                    "Tabs",
                    "TabList",
                    format!("Selected: {}", self.tabs.selected_index),
                    [0.2, 0.45, 0.95, 1.0],
                    "pill",
                ),
                (
                    "TopNav",
                    "Navigation",
                    format!("items: {}", self.top_nav.items.len()),
                    [0.2, 0.45, 0.95, 1.0],
                    "line",
                ),
            ],
            Stage::W5 => vec![
                (
                    "ColorArea",
                    "Group",
                    format!("X: {:.2}, Y: {:.2}", self.color_area.x, self.color_area.y),
                    [0.8, 0.3, 0.6, 1.0],
                    "rect",
                ),
                (
                    "ColorSlider",
                    "Slider",
                    format!("Val: {:.2}", self.color_slider.value),
                    [0.9, 0.4, 0.2, 1.0],
                    "pill",
                ),
                (
                    "ColorWheel",
                    "Slider",
                    format!("Hue: {:.0}°", self.color_wheel.hue),
                    [0.3, 0.7, 0.8, 1.0],
                    "circle",
                ),
                (
                    "ColorField",
                    "TextInput",
                    format!("Val: {}", self.color_field.value),
                    [0.9, 0.9, 0.9, 1.0],
                    "pill",
                ),
                (
                    "Swatch",
                    "Button",
                    format!("Selected: {}", self.swatch.selected),
                    self.swatch.color,
                    "rect",
                ),
                (
                    "SwatchGroup",
                    "Group",
                    format!("Items: {}", self.swatch_group.items.len()),
                    [0.2, 0.8, 0.5, 1.0],
                    "rect",
                ),
            ],
        }
    }

    fn on_click(&mut self, _x: f32, _y: f32) {
        // Toggle/Cycle representative states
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
                let sf = window.scale_factor() as f32;
                // Header tab click?
                if y <= 60.0 * sf {
                    let [win_w, _] = window.size();
                    let tab_w = (win_w as f32 - 40.0 * sf) / 5.0;
                    if x >= 20.0 * sf && x < 20.0 * sf + tab_w * 5.0 {
                        let idx = ((x - 20.0 * sf) / tab_w) as usize;
                        self.stage = match idx {
                            0 => Stage::W1,
                            1 => Stage::W2,
                            2 => Stage::W3,
                            3 => Stage::W4,
                            _ => Stage::W5,
                        };
                    }
                } else {
                    self.on_click(x, y);
                }
            }
            Input::Key { key, modifiers: _ } => match key {
                Key::Character(c) => match c {
                    '1' => self.stage = Stage::W1,
                    '2' => self.stage = Stage::W2,
                    '3' => self.stage = Stage::W3,
                    '4' => self.stage = Stage::W4,
                    '5' => self.stage = Stage::W5,
                    't' | 'T' => {
                        self.theme = match self.theme {
                            Theme::Light => Theme::Dark,
                            Theme::Dark => Theme::Light,
                        };
                    }
                    _ => {}
                },
                Key::ArrowRight => self.stage = self.stage.next(),
                Key::ArrowLeft => self.stage = self.stage.prev(),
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
