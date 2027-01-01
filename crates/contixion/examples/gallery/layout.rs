use super::*;

/// 切替チップの左端 (論理 px)。検索欄の右に 3 個並ぶ。
pub(super) const fn chip_x(index: usize) -> f32 {
    SEARCH_X + SEARCH_W + 16.0 + (CHIP_W + CHIP_GAP) * index as f32
}

impl GalleryApp<'_> {
    /// 固定表示のツールバーと左サイドナビ。本文の上に重ねる。
    pub(super) fn chrome_view(&self, lw: f32, lh: f32) -> View {
        let Palette {
            bar_bg,
            card_border,
            text,
            sub,
            ..
        } = self.theme.palette(self.scale);
        let accent = view::token_color("accent-background-color-default", self.theme, self.scale);
        let on_accent = view::token_color("static-white-text-color", self.theme, self.scale);

        let search = self.target_widget(
            Slot::GallerySearch,
            self.gallery_search
                .view(self.theme, self.scale)
                .width(SEARCH_W),
        );
        let chips = [
            format!(
                "Theme: {}",
                match self.theme {
                    Theme::Light => "Light",
                    Theme::Dark => "Dark",
                }
            ),
            format!(
                "Scale: {}",
                match self.scale {
                    Scale::Desktop => "Desktop",
                    Scale::Mobile => "Mobile",
                }
            ),
            format!(
                "Motion: {}",
                match self.motion_preference() {
                    MotionPreference::Full => "Full",
                    MotionPreference::Reduced => "Reduced",
                }
            ),
        ];
        let mut toolbar = View::row()
            .size(lw, TOOLBAR_H)
            .pad(16.0, 10.0, 16.0, 10.0)
            .gap(16.0)
            .align_center()
            .fill(bar_bg)
            .border(1.0, card_border)
            .with(View::text("contixion Gallery", 16.0, 700.0, text).width(SEARCH_X - 32.0))
            .with(search);
        for label in chips {
            toolbar = toolbar.with(
                View::row()
                    .size(CHIP_W, 36.0)
                    .radius(6.0)
                    .fill(accent)
                    .align_center()
                    .justify_center()
                    .with(View::text(label, 13.0, 600.0, on_accent)),
            );
        }

        let mut nav = View::column()
            .size(NAV_W, lh - TOOLBAR_H - FOOTER_H)
            .at(0.0, TOOLBAR_H)
            .pad(12.0, 12.0, 12.0, 12.0)
            .gap(4.0)
            .fill(bar_bg)
            .border(1.0, card_border);
        for category in Category::ALL {
            let (shown, total) = counts(category);
            let active = self.nav_category == Some(category);
            nav = nav.with(
                View::row()
                    .size(NAV_W - 24.0, NAV_ROW_H)
                    .pad_x(10.0)
                    .radius(6.0)
                    .fill(if active { accent } else { view::CLEAR })
                    .align_center()
                    .with(
                        View::text(
                            category.label(),
                            14.0,
                            if active { 700.0 } else { 500.0 },
                            if active { on_accent } else { text },
                        )
                        .width(NAV_W - 84.0),
                    )
                    .with(View::text(
                        format!("{shown}/{total}"),
                        12.0,
                        500.0,
                        if active { on_accent } else { sub },
                    )),
            );
        }
        let (shown, total) = Category::ALL
            .iter()
            .map(|&c| counts(c))
            .fold((0, 0), |(s, t), (cs, ct)| (s + cs, t + ct));
        nav = nav.with(View::text(
            format!("掲載 {shown} / 全 {total} (TODO {})", total - shown),
            12.0,
            500.0,
            sub,
        ));

        View::boxed().size(lw, lh).with(toolbar).with(nav)
    }

    /// カテゴリ見出し＋未掲載 TODO＋カード格子を縦に並べた本文。
    /// 左と上は固定表示のサイドナビ／ツールバー分だけ空ける。
    pub(super) fn cards(&self, columns: usize, card_w: f32) -> View {
        let Palette {
            card_bg,
            card_border,
            text,
            sub,
            ..
        } = self.theme.palette(self.scale);
        let query = self.gallery_search.input.text.as_str();
        let items = self.all_items();
        let mut content = View::column()
            .pad(NAV_W + 24.0, TOOLBAR_H + 16.0, 24.0, 16.0)
            .gap(16.0);
        for category in Category::ALL {
            let section: Vec<&StageItem> = items
                .iter()
                .filter(|item| item.1 == category && matches(item.2, query))
                .collect();
            let todo: Vec<&str> = todo_names(category)
                .into_iter()
                .filter(|name| matches(name, query))
                .collect();
            if section.is_empty() && todo.is_empty() {
                continue;
            }
            let (shown, total) = counts(category);
            let heading = View::row()
                .pad_y(6.0)
                .gap(12.0)
                .align_center()
                .with(View::text(category.label(), 20.0, 700.0, text))
                .with(View::text(format!("{shown}/{total}"), 13.0, 500.0, sub))
                .target(WidgetId::new(category.heading_slot(), None).tag());
            content = content.with(heading);
            if !todo.is_empty() {
                content = content.with(View::text(
                    format!("TODO 未掲載: {}", todo.join(", ")),
                    11.0,
                    400.0,
                    sub,
                ));
            }
            for chunk in section.chunks(columns) {
                let mut row = View::row().gap(16.0).stretch();
                for (slot, _, name, role, info, widget) in chunk {
                    let card = View::column()
                        .width(card_w)
                        .pad_all(16.0)
                        .gap(10.0)
                        .fill(card_bg)
                        .border(1.0, card_border)
                        .radius(8.0);
                    let widget = self.scrolled(*slot, widget.clone());
                    let (card, widget) = self.target_card(*slot, card, widget);
                    row = row.with(
                        card.with(View::text(*name, 15.0, 700.0, text))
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
                "Keys: [Wheel/↑↓/PgUp/PgDn]: スクロール | [T]: Theme | [S]: Scale | [R]: Reduced motion | [M]: MenuBar | [Esc/Enter]: 入力解除",
                12.0,
                500.0,
                text,
            ))
    }
}
