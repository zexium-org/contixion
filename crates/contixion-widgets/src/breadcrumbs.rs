//! Breadcrumbs ウィジェット (SDD 準拠)。
//!
//! SDD の `items`, `is_multiline`, `size`, `size_override` は未対応。`separator` を描画に反映する。
//!
//! `is_truncated` のとき、先頭に truncated-menu ボタン (省略記号) を描き、末尾の項目を並べる。
//! `ToggleTruncatedMenu` で省略された項目のメニュー (`is_open` が `aria-expanded`、ボタンは
//! `aria-haspopup="menu"`) を開閉し、`DismissTruncatedMenu` と項目の選択で閉じる。
//! 通常の `view(theme, scale)` には利用可能幅が無いため、省略判定はホストが幅とテキスト測定を渡す
//! `fit` (状態へ記録し `is_truncated` も導出する) か `view_with` (その場で判定) で行う
//! (`ListView::view_with`・`MenuState::levels` と同じ方式)。項目幅は項目の `View` を仮の親へ
//! 置いて測る (`Menu` の probe と同じ)。全部収まれば省略しない。収まらなければ省略記号と
//! 収まる分だけ末尾の項目を並べ (最低でも末尾 1 件)、残りをメニューに入れる。
//! 判定前は `is_truncated` の指定どおり末尾 1 件だけを並べる。

use std::ops::{Deref, DerefMut};

use crate::common::resolve_color_or;
use crate::menu::{MenuItemData, MenuState};
use crate::tokens::{Scale, Theme, TokenName, TokenValue, resolve};
use accesskit::{HasPopup, Node as AccessNode, NodeId as AccessNodeId, Role};
use contixion_core::{Effect, Reducer};
use contixion_design_data::components::{BreadcrumbsOptions, BreadcrumbsSeparator};
use contixion_icons::IconName;
use contixion_layout::compute;

use crate::view::Measure;

/// 寸法を測る仮の親の一辺 (`Menu` の probe と同じ)。
const PROBE: f32 = 16_384.0;

/// `view` を仮の親へ置いて測った幅。測れなければ無限大 (収まらない扱い)。
fn probe_width(view: &crate::view::View, measure: Measure<'_>) -> f32 {
    let Ok(built) = crate::view::View::boxed()
        .size(PROBE, PROBE)
        .with(view.clone())
        .build(measure)
    else {
        return f32::INFINITY;
    };
    let layout = compute(&built.tree, [PROBE, PROBE]);
    layout.rects.get(2).map_or(f32::INFINITY, |rect| rect.width)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BreadcrumbItem {
    pub label: String,
    pub href: Option<String>,
}

impl BreadcrumbItem {
    #[must_use]
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            href: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct BreadcrumbsState {
    pub options: BreadcrumbsOptions,
    pub items: Vec<BreadcrumbItem>,
    pub selected_index: Option<usize>,
    pub compact: bool,
    pub disabled: bool,
    pub hovered: Option<usize>,
    pub focused: Option<usize>,
    pub active: Option<usize>,
    /// 項目の上に落とす中身が入っている。
    pub drop_target: Option<usize>,
    /// truncated-menu が開いているか。
    pub is_open: bool,
    /// `fit` が判定した、省略する先頭からの項目数。0 は未判定か省略なし
    /// (未判定で `is_truncated` のときは末尾 1 件だけ並べる従来の描画)。
    pub hidden_count: usize,
}

impl Deref for BreadcrumbsState {
    type Target = BreadcrumbsOptions;
    fn deref(&self) -> &Self::Target {
        &self.options
    }
}

impl DerefMut for BreadcrumbsState {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.options
    }
}

impl BreadcrumbsState {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn height(&self, scale: Scale) -> f32 {
        let tok = if self.compact {
            TokenName::BreadcrumbsHeightCompact
        } else {
            TokenName::BreadcrumbsHeight
        };
        match resolve(tok, Theme::Light, scale) {
            Some(TokenValue::Length(v)) => v,
            _ => 40.0,
        }
    }

    #[must_use]
    pub fn start_edge_to_text(&self, scale: Scale) -> f32 {
        match resolve(TokenName::BreadcrumbsStartEdgeToText, Theme::Light, scale) {
            Some(TokenValue::Length(v)) => v,
            _ => 9.0,
        }
    }

    #[must_use]
    fn corner_radius(scale: Scale) -> f32 {
        match resolve(TokenName::CornerRadius100, Theme::Light, scale) {
            Some(TokenValue::Length(v)) => v,
            _ => 4.0,
        }
    }

    #[must_use]
    pub fn content_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        resolve_color_or(
            Some(TokenName::NeutralSubduedContentColorDefault),
            theme,
            scale,
            [0.31, 0.31, 0.31, 1.0],
        )
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::Navigation
    }

    #[must_use]
    pub const fn with_truncated(mut self, truncated: bool) -> Self {
        self.options.is_truncated = truncated;
        self.hidden_count = 0;
        if !truncated {
            self.is_open = false;
        }
        self
    }

    /// 実際に省略する項目数。判定済みは `hidden_count`、未判定で `is_truncated` なら末尾以外全部。
    fn effective_hidden(&self) -> usize {
        if !self.options.is_truncated || self.items.len() <= 1 {
            0
        } else if self.hidden_count == 0 {
            self.items.len() - 1
        } else {
            self.hidden_count.min(self.items.len() - 1)
        }
    }

    /// 利用可能幅 `available_width` に収まるか測り、`hidden_count` と `is_truncated` を導出する。
    /// 全部収まれば省略せずメニューも閉じる。収まらなければ省略記号と収まる分の末尾項目を
    /// 並べる (最低でも末尾 1 件)。幅が非数なら 0 として扱う。
    pub fn fit(&mut self, scale: Scale, measure: Measure<'_>, available_width: f32) {
        let available = if available_width.is_nan() {
            0.0
        } else {
            available_width.max(0.0)
        };
        let fs = crate::view::font(crate::common::Size::M, scale);
        let gap = 8.0 - crate::view::RING_WIDTH;
        let separator = if self.options.separator == BreadcrumbsSeparator::Chevron {
            fs * 1.2
        } else {
            0.0
        };
        let last = self.items.len().saturating_sub(1);
        let current = self.selected_index.map_or(last, |index| index.min(last));
        let widths: Vec<f32> = self
            .items
            .iter()
            .enumerate()
            .map(|(index, item)| {
                let weight = if index == current { 700.0 } else { 400.0 };
                let view = crate::view::View::text(item.label.clone(), fs, weight, [0.0; 4])
                    .radius(Self::corner_radius(scale))
                    .border(crate::view::RING_WIDTH, [0.0; 4]);
                probe_width(&view, measure)
            })
            .collect();
        // 子の列 (項目と区切り) の幅。区切りは子の 1 つとして数え、間隔は子の数 - 1。
        let row_width = |children: &[f32]| {
            children.iter().sum::<f32>()
                + gap * crate::num::usize_f32(children.len().saturating_sub(1))
        };
        let mut all = Vec::new();
        for (index, width) in widths.iter().enumerate() {
            if index > 0 && separator > 0.0 {
                all.push(separator);
            }
            all.push(*width);
        }
        if self.items.len() <= 1 || row_width(&all) <= available {
            self.hidden_count = 0;
            self.options.is_truncated = false;
            self.is_open = false;
            return;
        }
        // 末尾 k 件 + 省略記号 (+ 区切り) が収まる最大の k。最低 1 件。
        let ellipsis = fs * 1.2;
        let mut shown = 1;
        for k in 2..=self.items.len() {
            let mut children = vec![ellipsis];
            for width in &widths[self.items.len() - k..] {
                if separator > 0.0 {
                    children.push(separator);
                }
                children.push(*width);
            }
            if row_width(&children) <= available {
                shown = k;
            } else {
                break;
            }
        }
        self.hidden_count = self.items.len() - shown;
        self.options.is_truncated = true;
    }

    /// truncated-menu ボタンの `aria-expanded` に対応する開閉状態。
    #[must_use]
    pub const fn aria_expanded(&self) -> bool {
        self.is_open
    }

    /// truncated-menu ボタンの `aria-haspopup`。
    #[must_use]
    pub const fn aria_haspopup(&self) -> &'static str {
        "menu"
    }

    /// truncated-menu ボタンの役割。
    #[must_use]
    pub const fn truncated_menu_role(&self) -> Role {
        Role::Button
    }

    #[must_use]
    pub const fn truncated_menu_aria(&self) -> crate::view::Aria {
        crate::view::Aria::new(Role::Button)
            .expanded(self.aria_expanded())
            .has_popup(HasPopup::Menu)
    }

    #[must_use]
    pub fn truncated_menu_accesskit_node(&self, popup: Option<AccessNodeId>) -> AccessNode {
        self.truncated_menu_aria().accesskit_node(popup)
    }

    /// 省略された項目のメニュー (SDD の `menu` 合成)。
    #[must_use]
    pub fn truncated_menu(&self) -> MenuState {
        let mut menu = MenuState::new();
        let hidden = self.effective_hidden();
        menu.items = self.items[..hidden]
            .iter()
            .map(|item| {
                let mut entry = MenuItemData::new(item.label.clone());
                entry.disabled = self.disabled;
                entry
            })
            .collect();
        menu
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BreadcrumbsAction {
    Select(usize),
    SetCompact(bool),
    SetHovered(Option<usize>),
    SetFocused(Option<usize>),
    SetActive(Option<usize>),
    SetDropTarget(Option<usize>),
    /// truncated-menu ボタンの押下。`is_truncated` で有効なときだけ開閉する。
    ToggleTruncatedMenu,
    /// メニューを閉じる要求 (SDD `dismiss` / `menu.dismiss`)。開いているときだけ閉じる。
    DismissTruncatedMenu,
}

pub struct Breadcrumbs;

impl Reducer for Breadcrumbs {
    type State = BreadcrumbsState;
    type Action = BreadcrumbsAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            BreadcrumbsAction::Select(idx) => {
                if !state.disabled {
                    state.selected_index = Some(idx);
                    state.is_open = false;
                }
            }
            BreadcrumbsAction::ToggleTruncatedMenu => {
                if state.options.is_truncated && !state.disabled {
                    state.is_open = !state.is_open;
                }
            }
            BreadcrumbsAction::DismissTruncatedMenu => state.is_open = false,
            BreadcrumbsAction::SetCompact(compact) => {
                state.compact = compact;
            }
            BreadcrumbsAction::SetHovered(index) => {
                state.hovered = index.filter(|_| !state.disabled);
            }
            BreadcrumbsAction::SetFocused(index) => {
                state.focused = index.filter(|_| !state.disabled);
            }
            BreadcrumbsAction::SetActive(index) => state.active = index.filter(|_| !state.disabled),
            BreadcrumbsAction::SetDropTarget(index) => {
                state.drop_target = index.filter(|_| !state.disabled);
            }
        }
        Effect::none()
    }
}

use crate::view::{self, View};

impl BreadcrumbsState {
    /// 利用可能幅で判定してから描く。状態は変えない (`fit` の純粋版)。
    #[must_use]
    pub fn view_with(
        &self,
        theme: Theme,
        scale: Scale,
        measure: Measure<'_>,
        available_width: f32,
    ) -> View {
        let mut fitted = self.clone();
        fitted.fit(scale, measure, available_width);
        fitted.view(theme, scale)
    }

    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let fs = view::font(crate::common::Size::M, scale);
        let current_color = self.content_color(theme, scale);
        let subdued = view::subdued_color(theme, scale);
        let disabled = self.disabled;
        let last = self.items.len().saturating_sub(1);
        let current = self.selected_index.map_or(last, |index| index.min(last));
        let truncated = self.options.is_truncated && self.items.len() > 1;
        let mut v = View::row()
            .min_height(self.height(scale))
            .gap(8.0 - view::RING_WIDTH)
            .align_center();
        if truncated {
            v = v.with(
                View::icon(IconName::More, fs * 1.2, subdued).aria(self.truncated_menu_aria()),
            );
            if self.options.separator == BreadcrumbsSeparator::Chevron {
                v = v.with(View::icon(IconName::ChevronRight, fs * 1.2, subdued));
            }
        }
        // 省略時は末尾の項目を並べ、残りはメニューに入れる。
        let first = if truncated {
            self.effective_hidden()
        } else {
            0
        };
        for i in first..=last {
            let Some(item) = self.items.get(i) else {
                continue;
            };
            if i > first && self.options.separator == BreadcrumbsSeparator::Chevron {
                v = v.with(View::icon(IconName::ChevronRight, fs * 1.2, subdued));
            }
            let state =
                view::Interaction::at(i, (self.hovered, self.focused, self.active)).when(!disabled);
            let (weight, rest) = if i == current {
                (700.0, current_color)
            } else {
                (400.0, subdued)
            };
            let color = if disabled || state != view::Interaction::default() {
                state.content_color(theme, scale, disabled)
            } else {
                rest
            };
            let ring = if self.drop_target == Some(i) && !disabled {
                view::accent_color(theme, scale)
            } else {
                state.ring_color(theme, scale)
            };
            v = v.with(
                View::text(item.label.clone(), fs, weight, color)
                    .radius(Self::corner_radius(scale))
                    .border(view::RING_WIDTH, ring),
            );
        }
        if truncated && self.is_open {
            // 開いているメニューを並びの下に組む。浮かせる配置はホストの層が行う。
            View::column()
                .gap(4.0)
                .with(v)
                .with(self.truncated_menu().view(theme, scale))
        } else {
            v
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> BreadcrumbsState {
        let mut state = BreadcrumbsState::new().with_truncated(true);
        state.items = ["Home", "Projects", "Current"]
            .into_iter()
            .map(BreadcrumbItem::new)
            .collect();
        state
    }

    fn act(state: &mut BreadcrumbsState, action: BreadcrumbsAction) {
        let _ = Breadcrumbs.reduce(state, action);
    }

    #[test]
    fn truncated_menu_toggles_and_dismisses() {
        let mut state = fixture();
        assert_eq!(state.aria_haspopup(), "menu");
        act(&mut state, BreadcrumbsAction::ToggleTruncatedMenu);
        assert!(state.is_open && state.aria_expanded());
        act(&mut state, BreadcrumbsAction::DismissTruncatedMenu);
        assert!(!state.is_open);
        act(&mut state, BreadcrumbsAction::ToggleTruncatedMenu);
        act(&mut state, BreadcrumbsAction::Select(0));
        assert!(!state.is_open);
        assert_eq!(state.selected_index, Some(0));
    }

    #[test]
    fn not_truncated_ignores_toggle() {
        let mut state = fixture().with_truncated(false);
        act(&mut state, BreadcrumbsAction::ToggleTruncatedMenu);
        assert!(!state.is_open);
    }

    #[test]
    fn truncated_menu_holds_hidden_items() {
        let menu = fixture().truncated_menu();
        let labels: Vec<&str> = menu.items.iter().map(|item| item.label.as_str()).collect();
        assert_eq!(labels, ["Home", "Projects"]);
    }

    fn measure(run: &crate::view::TextRun) -> [f32; 2] {
        [
            crate::num::usize_f32(run.text.chars().count()) * run.size * 0.5,
            run.size,
        ]
    }

    fn texts(view: &View, out: &mut Vec<String>) {
        if let Some(text) = &view.text {
            out.push(text.text.clone());
        }
        for child in &view.children {
            texts(child, out);
        }
    }

    #[test]
    fn fit_wide_does_not_truncate() {
        let mut state = fixture();
        state.fit(Scale::Desktop, &measure, 10_000.0);
        assert!(!state.options.is_truncated);
        assert_eq!(state.hidden_count, 0);
        assert!(state.truncated_menu().items.is_empty());
        act(&mut state, BreadcrumbsAction::ToggleTruncatedMenu);
        assert!(!state.is_open);
    }

    #[test]
    fn fit_narrow_truncates_to_last_and_menu_holds_rest() {
        let mut state = fixture().with_truncated(false);
        state.fit(Scale::Desktop, &measure, 120.0);
        assert!(state.options.is_truncated);
        assert_eq!(state.hidden_count, 2);
        let labels: Vec<String> = state
            .truncated_menu()
            .items
            .iter()
            .map(|item| item.label.clone())
            .collect();
        assert_eq!(labels, ["Home", "Projects"]);
        let mut drawn = Vec::new();
        texts(&state.view(Theme::Light, Scale::Desktop), &mut drawn);
        assert_eq!(drawn, ["Current"]);
        act(&mut state, BreadcrumbsAction::ToggleTruncatedMenu);
        assert!(state.is_open);
    }

    #[test]
    fn fit_medium_keeps_trailing_items_that_fit() {
        let mut state = fixture().with_truncated(false);
        // 全部は収まらないが、末尾 2 件 + 省略記号は収まる幅。
        state.fit(Scale::Desktop, &measure, 180.0);
        assert_eq!(state.hidden_count, 1);
        let mut drawn = Vec::new();
        texts(
            &state.view_with(Theme::Light, Scale::Desktop, &measure, 180.0),
            &mut drawn,
        );
        assert_eq!(drawn, ["Projects", "Current"]);
    }
}
