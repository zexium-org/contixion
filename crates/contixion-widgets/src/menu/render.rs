use super::*;

/// `levels` が `View::target` に付ける部位。`tag` の値はホストが決める。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuPart {
    /// `level` 階層 (根は 0) の `index` 番目の項目。
    Item { level: usize, index: usize },
    /// 根の階層の `ScrollView` の部位。
    Scroll(ScrollPart),
}

/// 浮かせた Menu の配置先。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MenuSite {
    /// 基準となる矩形 [x, y, 幅, 高さ]。
    pub anchor: [f32; 4],
    pub placement: PopoverPlacement,
    /// 基準から離す距離。
    pub offset: f32,
    /// 画面の [幅, 高さ]。
    pub viewport: [f32; 2],
}

/// 描画に使う寸法。
#[derive(Debug, Clone, Copy)]
pub(super) struct Look {
    pub(super) theme: Theme,
    pub(super) scale: Scale,
    pub(super) font: f32,
    pub(super) item_height: f32,
    pub(super) divider_height: f32,
}

impl Look {
    pub(super) fn new(state: &MenuState, theme: Theme, scale: Scale) -> Self {
        Self {
            theme,
            scale,
            font: view::font(Size::M, scale),
            item_height: state.item_height(scale),
            divider_height: divider_height(scale),
        }
    }
}

pub(super) fn row_view(look: Look, item: &MenuItemData, highlighted: bool, selected: bool) -> View {
    let Look {
        theme,
        scale,
        font,
        item_height,
        divider_height,
    } = look;
    let subdued = view::subdued_color(theme, scale);
    match &item.kind {
        MenuItemKind::Divider => View::row()
            .min_height(divider_height)
            .pad_x(PAD_X)
            .align_center()
            .with(
                View::boxed()
                    .height(1.0)
                    .grow(1.0)
                    .fill(view::gray(300, theme, scale)),
            ),
        MenuItemKind::Section(title) => View::row()
            .min_height(item_height)
            .pad_x(PAD_X)
            .align_center()
            .with(View::text(title.clone(), font, 700.0, subdued).grow(1.0)),
        MenuItemKind::Item | MenuItemKind::Submenu => {
            let color = view::content_color(theme, scale, item.disabled);
            let accent = view::accent_color(theme, scale);
            let icon = font * 1.2;
            let mut row = View::row()
                .min_height(item_height)
                .pad_x(PAD_X)
                .gap(GAP)
                .align_center();
            if highlighted && !item.disabled {
                let hover = view::token_color("menu-item-background-color-hover", theme, scale);
                row = row.fill(hover);
            }
            if let Some(name) = item.icon {
                row = row.with(View::icon(name, icon, color));
            }
            row = row.with(View::text(item.label.clone(), font, 400.0, color).grow(1.0));
            if let Some(shortcut) = &item.shortcut {
                row = row.with(View::text(shortcut.clone(), font, 400.0, subdued));
            }
            match (&item.kind, item.checked) {
                (MenuItemKind::Submenu, _) => {
                    row.with(View::icon(IconName::ChevronRight, icon, color))
                }
                (_, Some(true)) => row.with(View::icon(IconName::Checkmark, icon, accent)),
                (_, Some(false)) => row.with(View::boxed().size(icon, icon)),
                (_, None) if item.selected || selected => {
                    row.with(View::icon(IconName::Checkmark, icon, accent))
                }
                _ => row,
            }
        }
    }
}

/// 仮の親へ置いて測った、面の寸法と、指定した項目の矩形。
pub(super) struct Probe {
    pub(super) size: [f32; 2],
    pub(super) row: Option<[f32; 4]>,
}

pub(super) fn probe(view: &View, measure: Measure<'_>, row_tag: Option<u32>) -> Option<Probe> {
    let built = View::boxed()
        .size(PROBE, PROBE)
        .with(view.clone())
        .build(measure)
        .ok()?;
    let layout = compute(&built.tree, [PROBE, PROBE]);
    let surface = layout.rects.get(2)?;
    let row = row_tag.and_then(|wanted| {
        let target = built.targets.iter().find(|target| target.tag == wanted)?;
        let rect = layout.rects.get(built.tree.index(target.node))?;
        Some([rect.x, rect.y, rect.width, rect.height])
    });
    Some(Probe {
        size: [surface.width, surface.height],
        row,
    })
}

impl MenuState {
    /// `level` 階層の面。`window` が `Some` なら、内容を [幅, 高さ] の窓へ入れてスクロールできるようにする。
    pub(super) fn level_view(
        &self,
        look: Look,
        level: usize,
        tag: Option<&dyn Fn(MenuPart) -> u32>,
        window: Option<[f32; 2]>,
    ) -> View {
        let path = self.open_submenu.get(..level).unwrap_or_default();
        let items = items_at(&self.items, path).unwrap_or_default();
        let highlighted = match self.open_submenu.get(level) {
            Some(&open) => Some(open),
            None => self.focused,
        };
        let rows = items.iter().enumerate().map(|(index, item)| {
            let selected = level == 0 && self.selected_index == Some(index);
            let row = row_view(look, item, highlighted == Some(index), selected);
            let row = match self.item_aria(level, index) {
                Some(aria) => row.aria(aria),
                None => row,
            };
            match tag {
                Some(tag) => row.target(tag(MenuPart::Item { level, index })),
                None => row,
            }
        });
        let surface = view::surface(look.theme, look.scale)
            .aria(view::Aria::new(Role::Menu))
            .min_size(MIN_WIDTH, 8.0)
            .stretch();
        match window {
            None => surface.pad_y(PAD_Y).with_all(rows),
            Some([width, height]) => {
                let content = View::column()
                    .stretch()
                    .pad_y(PAD_Y)
                    .min_width(width)
                    .with_all(rows);
                let scroll_tag = |part| tag.map_or(0, |tag| tag(MenuPart::Scroll(part)));
                surface.with(self.scroll.view_with(
                    look.theme,
                    look.scale,
                    [width, height],
                    content,
                    scroll_tag,
                ))
            }
        }
    }

    /// 根の階層の面。サブメニューと `max_height` は反映しない。
    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        self.view_with_presence(theme, scale, self.presence_value())
    }

    /// 進行率 `presence` を指定して描く。論理開閉をホストが持つ場合に、
    /// [`MenuState::presence_value_for`] の実効値を渡す。
    #[must_use]
    pub fn view_with_presence(&self, theme: Theme, scale: Scale, presence: f32) -> View {
        if presence <= 0.0 {
            return View::empty();
        }
        self.level_view(Look::new(self, theme, scale), 0, None, None)
            .at(0.0, (1.0 - presence) * 4.0)
            .opacity(presence)
    }

    /// 開いている全階層の面。背面から前面の順で、各 `View` は `at` で画面座標へ置いてある。
    /// ホストが画面根の `Box` へ順に子として加える (D2)。
    ///
    /// 根は `site` へ `place` で置く。サブメニューは、開いている項目の右へ置き、画面端で左へ反転する。
    /// `tag` は項目と `ScrollView` の部位を `View::target` の `tag` へ変換する。
    #[must_use]
    pub fn levels(
        &self,
        theme: Theme,
        scale: Scale,
        measure: Measure<'_>,
        site: MenuSite,
        tag: impl Fn(MenuPart) -> u32,
    ) -> Vec<View> {
        self.levels_with_presence(theme, scale, measure, site, tag, self.presence_value())
    }

    /// 進行率 `presence` を指定して全階層を描く。[`MenuState::view_with_presence`] 参照。
    #[must_use]
    pub fn levels_with_presence(
        &self,
        theme: Theme,
        scale: Scale,
        measure: Measure<'_>,
        site: MenuSite,
        tag: impl Fn(MenuPart) -> u32,
        presence: f32,
    ) -> Vec<View> {
        if presence <= 0.0 {
            return Vec::new();
        }
        let look = Look::new(self, theme, scale);
        let border = border_width(scale);
        let mut views = Vec::with_capacity(self.open_submenu.len() + 1);
        let mut parent = site.anchor;
        for level in 0..=self.open_submenu.len() {
            let row_tag = self
                .open_submenu
                .get(level)
                .map(|&index| tag(MenuPart::Item { level, index }));
            let mut view = self.level_view(look, level, Some(&tag), None);
            let Some(mut probed) = probe(&view, measure, row_tag) else {
                break;
            };
            if level == 0
                && let Some(max) = self.max_height
                && probed.size[1] > max
            {
                let window = [
                    2.0f32.mul_add(-border, probed.size[0]),
                    2.0f32.mul_add(-border, max).max(0.0),
                ];
                view = self.level_view(look, level, Some(&tag), Some(window));
                let Some(scrolled) = probe(&view, measure, row_tag) else {
                    break;
                };
                probed = scrolled;
            }
            let (placement, offset) = if level == 0 {
                (site.placement, site.offset)
            } else {
                (PopoverPlacement::Right, 0.0)
            };
            let ([x, y], _) = place(parent, probed.size, site.viewport, placement, offset);
            if let Some([row_x, row_y, width, height]) = probed.row {
                parent = [x + row_x, y + row_y, width, height];
            }
            views.push(view.opacity(presence).at(x, y + (1.0 - presence) * 4.0));
        }
        views
    }
}
