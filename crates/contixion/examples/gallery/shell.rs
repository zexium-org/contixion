use super::*;

/// 中心 `center`、振幅 `amplitude`、周波数 `hz` (Hz)、位相 `phase` (rad) の正弦波の時刻 `t` (秒) の値。
pub(super) fn swing(center: f32, amplitude: f32, hz: f32, phase: f32, t: f32) -> f32 {
    amplitude.mul_add((TAU * hz).mul_add(t, phase).sin(), center)
}

impl Shell for GalleryApp<'_> {
    const LABEL: &'static str = "contixion Gallery";

    fn parts(&mut self, [lw, lh]: [f32; 2]) -> Parts {
        let Palette {
            bg, bar_bg, sub, ..
        } = self.theme.palette(self.scale);

        // ツールバーとサイドナビは固定表示。本文はその下を単一縦スクロールする。
        let header = self.chrome_view(lw, lh);
        let avail = lw - NAV_W - 48.0;
        let columns = f32_usize(((avail + 16.0) / (360.0 + 16.0)).floor()).max(1);
        let card_w = 16.0f32.mul_add(-usize_f32(columns - 1), avail) / usize_f32(columns);
        self.update_area(Slot::TextArea, card_w);
        let content = self.cards(columns, card_w);

        let footer = Self::footer(lw, lh, bar_bg, sub);

        Parts {
            theme: self.theme,
            bg,
            header,
            // 帯は画面全体。固定表示の検索欄もヒット対象にする。
            header_h: 0.0,
            content,
            footer,
            footer_h: FOOTER_H,
            drag_label: self.drag_label(),
        }
    }

    fn row_drag_kind(&self, slot: Slot) -> Option<u32> {
        (slot == Slot::ListView).then_some(ROW_KIND)
    }

    /// 内部ドラッグ中の端スクロールと、合成した音量信号で `LevelMeter` を進める。
    fn tick(&mut self, lap: Lap) {
        self.tick_row_drag(lap.elapsed.as_secs_f32(), EDGE_SPEED_MAX);
        self.basics
            .progress_circle
            .set_motion_preference(self.motion_preference());
        self.basics
            .progress_circle
            .tick(lap.elapsed, lap.since_start);
        let preference = self.motion_preference();
        self.basics.button.set_motion_preference(preference);
        self.basics.button.tick(lap.elapsed);
        self.basics.action_button.set_motion_preference(preference);
        self.basics.action_button.tick(lap.elapsed);
        self.layouts.accordion.set_motion_preference(preference);
        self.layouts.accordion.tick(lap.elapsed);
        self.layouts.tabs.set_motion_preference(preference);
        self.layouts.tabs.tick(lap.elapsed);
        self.inputs.in_field_progress = self
            .inputs
            .in_field_progress
            .with_motion_preference(preference);
        self.inputs.in_field_progress.tick(lap.since_start);
        // 検索クエリが変わったら先頭へ戻す。
        if self.gallery_search.input.text != self.last_query {
            self.last_query = self.gallery_search.input.text.clone();
            self.scroll_page_to_top();
        }
        let t = lap.since_start.as_secs_f32();
        self.basics.level_meter.send(LevelMeterAction::Update {
            levels: vec![
                swing(-30.0, 24.0, 0.5, 0.0, t),
                swing(-24.0, 20.0, 0.35, 1.0, t),
            ],
            elapsed_ms: u32::try_from(lap.elapsed.as_millis()).unwrap_or(u32::MAX),
        });
    }

    fn animating(&self) -> bool {
        self.motion_preference() == MotionPreference::Full
            || self.basics.progress_circle.animating()
            || self.basics.button.animating()
            || self.basics.action_button.animating()
            || self.layouts.accordion.animating()
            || self.layouts.tabs.animating()
            || self.inputs.in_field_progress.animating()
    }

    fn reflow(&mut self) {
        let rows = flatten_tree(&self.layouts.tree_view.expanded, TREE_NODES, 4);
        self.layouts.tree_view.send(TreeViewAction::SetRows(rows));
    }

    fn press_chrome(&mut self, window: &Window, [x, y]: [f32; 2]) -> bool {
        let sf = f64_f32(window.scale_factor());
        let (x, y) = (x / sf, y / sf);
        if y < TOOLBAR_H {
            // 検索欄は通常のヒット配送へ渡す。
            if (SEARCH_X..SEARCH_X + SEARCH_W).contains(&x) {
                return false;
            }
            for index in 0..3 {
                if (chip_x(index)..chip_x(index) + CHIP_W).contains(&x) {
                    match index {
                        0 => self.toggle_theme(),
                        1 => self.toggle_scale(),
                        _ => self.toggle_motion(),
                    }
                    return true;
                }
            }
            return true;
        }
        if x < NAV_W {
            let row = f32_usize(((y - TOOLBAR_H - 12.0) / (NAV_ROW_H + 4.0)).floor());
            if let Some(&category) = Category::ALL.get(row) {
                self.reset_and_apply(window);
                self.jump_to(category);
            }
            return true;
        }
        false
    }

    fn apply(&mut self, _window: &Window, event: PointerEvent<Slot>) {
        match event {
            PointerEvent::Activated(Slot::CloseButton)
            | PointerEvent::Item {
                slot: Slot::ActionBar,
                item: Some(0),
            } => self.clicks.close += 1,
            PointerEvent::Clicked(Slot::Button) => self.clicks.button += 1,
            PointerEvent::Clicked(Slot::Link) => self.clicks.link += 1,
            PointerEvent::Dropped(end) => self.drop_row(end),
            _ => {}
        }
    }

    fn accept_files(&mut self, paths: &[PathBuf]) {
        self.dropped.extend(paths.iter().map(|path| {
            path.file_name().map_or_else(
                || path.display().to_string(),
                |name| name.to_string_lossy().into_owned(),
            )
        }));
    }

    fn unhandled(&mut self, window: &Window, input: &Input) {
        if let Input::Text(text) = input {
            self.shortcut(window, text);
        }
    }
}
