use super::*;

/// 中心 `center`、振幅 `amplitude`、周波数 `hz` (Hz)、位相 `phase` (rad) の正弦波の時刻 `t` (秒) の値。
pub(super) fn swing(center: f32, amplitude: f32, hz: f32, phase: f32, t: f32) -> f32 {
    amplitude.mul_add((TAU * hz).mul_add(t, phase).sin(), center)
}

impl Shell for GalleryApp {
    const LABEL: &'static str = "contixion Gallery";

    fn parts(&mut self, [lw, lh]: [f32; 2]) -> Parts {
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
        self.update_area(Slot::TextArea, card_w);
        let content = self.cards(columns, card_w);

        let footer = Self::footer(lw, lh, bar_bg, sub);

        Parts {
            theme: self.theme,
            bg,
            header,
            header_h: HEADER_H,
            content,
            footer,
            footer_h: FOOTER_H,
            drag_label: self.drag_label(),
        }
    }

    fn row_drag_kind(&self, slot: Slot) -> Option<u32> {
        (slot == Slot::ListView).then_some(ROW_KIND)
    }

    /// 内部ドラッグ中の端スクロールを進め、W1 を表示している間は合成した音量信号で `LevelMeter` を進める。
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
        if self.stage != Stage::W1 {
            return;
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
        self.stage == Stage::W1
            || self.basics.progress_circle.animating()
            || self.basics.button.animating()
            || self.basics.action_button.animating()
            || self.layouts.accordion.animating()
            || self.layouts.tabs.animating()
    }

    fn reflow(&mut self) {
        let rows = flatten_tree(&self.layouts.tree_view.expanded, TREE_NODES, 4);
        self.layouts.tree_view.send(TreeViewAction::SetRows(rows));
    }

    fn press_chrome(&mut self, window: &Window, [x, y]: [f32; 2]) -> bool {
        let sf = f64_f32(window.scale_factor());
        if y >= HEADER_H * sf {
            return false;
        }
        let [width, _] = window.size();
        let inset = HEADER_INSET * sf;
        let extent = 2.0f32.mul_add(-inset, u32_f32(width));
        if let Some(&stage) =
            equal_cell(x, inset, extent, Stage::ALL.len()).and_then(|index| Stage::ALL.get(index))
        {
            self.set_stage(window, stage);
        }
        true
    }

    fn apply(&mut self, event: PointerEvent<Slot>) {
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
        match input {
            Input::Text(text) => self.shortcut(window, text),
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
    }
}
