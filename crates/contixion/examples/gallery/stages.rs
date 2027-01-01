use super::*;

impl GalleryApp<'_> {
    /// 全カード (116 件)。カテゴリ分けはレジストリが決める。
    pub(super) fn all_items(&self) -> Vec<StageItem> {
        let mut items = Vec::new();
        items.extend(self.stage_w1_items());
        items.extend(self.stage_w2_items());
        items.extend(self.stage_w3_items());
        items.extend(self.stage_w4_items());
        items.extend(self.stage_w5_items());
        items.extend(self.stage_m1_items());
        items.extend(self.stage_m3_items());
        items.extend(self.stage_m4_items());
        items.extend(self.stage_m5_items());
        items.extend(self.stage_feedback_items());
        items.extend(self.stage_content_items());
        items.extend(self.stage_input_items());
        items.extend(self.stage_foundation_items());
        items
    }

    pub(super) fn stage_w1_items(&self) -> Vec<StageItem> {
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

    pub(super) fn stage_w2_items(&self) -> Vec<StageItem> {
        catalog!(
            self;
            TextField, "TextInput", self.text_field => ("Text: {}", self.text_field.input.text);
            TextArea, "MultilineTextInput", @view self.text_area
                    .field_view(self.theme, self.scale, self.editing.lines())
                    .width(self.editing.width()) => ("Lines: {}, Chars: {}", self.editing.lines().len(), self.text_area.character_count());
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

    pub(super) fn stage_w3_items(&self) -> Vec<StageItem> {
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

    pub(super) fn stage_w4_items(&self) -> Vec<StageItem> {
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
                    |part| self.part_tag(Slot::Table, part),
                ) => ("Selected: {:?}", self.layouts.table.selection.selected());
            Tabs, "TabList", self.layouts.tabs => ("Selected: {}", self.layouts.tabs.selected_index);
            TopNav, "Navigation", self.layouts.top_nav => ("Selected: {:?}", self.layouts.top_nav.selected_index);
        )
    }

    pub(super) fn stage_m1_items(&self) -> Vec<StageItem> {
        let hovered = self.ui.hot == Some(Slot::ScrollBar);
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
                    |part| self.part_tag(Slot::ScrollView, part),
                ) => ("Offset: {:.0}, Wheel: 見本の上", self.demo.offset[1]);
        )
    }

    pub(super) fn stage_m3_items(&self) -> Vec<StageItem> {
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
            ButtonGroup, "Group", self.groups.button_group => ("Clicked: {:?}", self.groups.button_group.clicked);
            ActionBar, "Group", @view bar => ("Count: {}, 左端の × で閉じる", self.groups.action_bar.count);
            CloseButton, "Button", self.groups.close_button => ("Clicks: {}", self.clicks.close);
        )
    }

    pub(super) fn stage_m4_items(&self) -> Vec<StageItem> {
        let area = View::column()
            .size(300.0, 96.0)
            .pad_all(12.0)
            .border(1.0, view::gray(300, self.theme, self.scale))
            .radius(6.0)
            .with(self.body("Right-click here"));
        catalog!(
            self;
            ContextMenu, "Menu", @view area => ("右クリックで開く。画面端で反転。Last: {}", self.ui.layers.log);
            ActionMenu, "Button", self.action_menu => ("Open: {}", self.action_menu.popover.open);
            MenuBar, "MenuBar", @view self.menu_bar.view(self.theme, self.scale, |index| {
                    Self::item_tag(Slot::MenuBar, index)
                }) => ("{}", "[M] でキー操作: ←→ ↑↓ Enter Esc、文字でタイプアヘッド".to_owned());
        )
    }

    pub(super) fn stage_w5_items(&self) -> Vec<StageItem> {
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

    /// `Dropzone` が受けたなら行の名前を記録し、`ListView` の行の上なら並び替える。
    pub(super) fn drop_row(&mut self, end: DragEnd<Slot>) {
        match end {
            DragEnd::Accepted {
                slot: Slot::Dropzone,
                payload,
            } => {
                let row = usize::try_from(payload.tag)
                    .ok()
                    .and_then(|index| self.order.get(index));
                if let Some(row) = row {
                    self.dropped.push(format!("Row {row}"));
                }
            }
            DragEnd::OverRow {
                slot: Slot::ListView,
                target,
                payload,
            } => reorder(&mut self.order, payload.tag, target),
            _ => {}
        }
    }

    /// ドラッグ中の行のラベル。
    pub(super) fn drag_label(&self) -> Option<String> {
        let payload = self.ui.drag.payload()?;
        let row = self.order.get(usize::try_from(payload.tag).ok()?)?;
        Some(format!("Row {row}"))
    }

    pub(super) fn shortcut(&mut self, _window: &Window, text: &str) {
        match text {
            "m" | "M" => self.arm_keyboard(),
            "t" | "T" => self.toggle_theme(),
            "s" | "S" => self.toggle_scale(),
            "r" | "R" => self.toggle_motion(),
            _ => {}
        }
    }

    pub(super) fn toggle_theme(&mut self) {
        self.theme = match self.theme {
            Theme::Light => Theme::Dark,
            Theme::Dark => Theme::Light,
        };
    }

    pub(super) fn toggle_scale(&mut self) {
        self.scale = match self.scale {
            Scale::Desktop => Scale::Mobile,
            Scale::Mobile => Scale::Desktop,
        };
    }

    pub(super) fn toggle_motion(&mut self) {
        let next = match self.motion_preference() {
            MotionPreference::Full => MotionPreference::Reduced,
            MotionPreference::Reduced => MotionPreference::Full,
        };
        self.set_motion_preference(next);
    }
}
