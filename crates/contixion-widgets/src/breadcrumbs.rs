//! Breadcrumbs ウィジェット (SDD 準拠)。
//!
//! SDD の `items`, `is_multiline`, `size`, `size_override` は未対応。`separator` を描画に反映する。
//!
//! `is_truncated` のとき、先頭に truncated-menu ボタン (省略記号) を描き、末尾の項目だけを並べる。
//! `ToggleTruncatedMenu` で残りの項目のメニュー (`is_open` が `aria-expanded`、ボタンは
//! `aria-haspopup="menu"`) を開閉し、`DismissTruncatedMenu` と項目の選択で閉じる。
//! 幅に収まる項目数の判定は行わない。

use std::ops::{Deref, DerefMut};

use crate::common::resolve_color_or;
use crate::menu::{MenuItemData, MenuState};
use crate::tokens::{Scale, Theme, TokenName, TokenValue, resolve};
use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_design_data::components::{BreadcrumbsOptions, BreadcrumbsSeparator};
use contixion_icons::IconName;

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
        if !truncated {
            self.is_open = false;
        }
        self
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

    /// 省略された項目のメニュー (SDD の `menu` 合成)。末尾以外の項目を入れる。
    #[must_use]
    pub fn truncated_menu(&self) -> MenuState {
        let mut menu = MenuState::new();
        let hidden = self.items.len().saturating_sub(1);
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
            v = v.with(View::icon(IconName::More, fs * 1.2, subdued));
            if self.options.separator == BreadcrumbsSeparator::Chevron {
                v = v.with(View::icon(IconName::ChevronRight, fs * 1.2, subdued));
            }
        }
        // 省略時は末尾の項目だけを並べ、残りはメニューに入れる。
        let shown = if truncated { last..=last } else { 0..=last };
        for i in shown {
            let Some(item) = self.items.get(i) else {
                continue;
            };
            if i > 0 && !truncated && self.options.separator == BreadcrumbsSeparator::Chevron {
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
}
