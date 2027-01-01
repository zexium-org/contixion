//! Sidenav ウィジェット (SDD `side-navigation` 準拠)。
//!
//! `selection_mode` が `None` のとき選択を受け付けない。`Multiple` は未対応 (単一選択として動く)。

use std::ops::{Deref, DerefMut};

use crate::tokens::{Scale, Theme, TokenName, TokenValue, resolve};
use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_design_data::components::{SideNavigationOptions, SideNavigationSelectionMode};
use contixion_icons::IconName;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SidenavItem {
    pub label: String,
    pub value: String,
    /// 項目のアイコン。`icon_only` ではこれだけを表示する。
    pub icon: Option<IconName>,
    /// 通知件数。`None` または 0 ではバッジを出さない。99 超は `99+`。
    pub badge: Option<u32>,
}

impl SidenavItem {
    #[must_use]
    pub fn new(label: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            value: value.into(),
            icon: None,
            badge: None,
        }
    }

    #[must_use]
    pub const fn with_icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    #[must_use]
    pub const fn with_badge(mut self, badge: Option<u32>) -> Self {
        self.badge = badge;
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SidenavState {
    pub options: SideNavigationOptions,
    pub items: Vec<SidenavItem>,
    pub selected_index: Option<usize>,
    pub disabled: bool,
    pub hovered: Option<usize>,
    pub focused: Option<usize>,
    pub active: Option<usize>,
    /// ラベルを出さずアイコンだけの細いレールにする。
    /// ラベルはホバー時のツールチップと読み上げ用に保持する。
    pub icon_only: bool,
}

impl Deref for SidenavState {
    type Target = SideNavigationOptions;
    fn deref(&self) -> &Self::Target {
        &self.options
    }
}

impl DerefMut for SidenavState {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.options
    }
}

impl SidenavState {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn with_options(mut self, options: SideNavigationOptions) -> Self {
        self.options = options;
        self
    }

    #[must_use]
    pub fn with_item(mut self, item: SidenavItem) -> Self {
        self.items.push(item);
        self
    }

    #[must_use]
    pub fn with_items(mut self, items: impl IntoIterator<Item = SidenavItem>) -> Self {
        self.items = items.into_iter().collect();
        self
    }

    #[must_use]
    pub const fn with_selected_index(mut self, index: usize) -> Self {
        self.selected_index = Some(index);
        self
    }

    #[must_use]
    pub const fn with_icon_only(mut self, icon_only: bool) -> Self {
        self.icon_only = icon_only;
        self
    }

    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    #[must_use]
    pub fn with_section_title(mut self, title: impl Into<String>) -> Self {
        self.options.section_title = Some(title.into());
        self
    }

    #[must_use]
    pub const fn with_selection_mode(mut self, mode: SideNavigationSelectionMode) -> Self {
        self.options.selection_mode = mode;
        self
    }

    #[must_use]
    pub fn item_height(&self, scale: Scale) -> f32 {
        match resolve(TokenName::ComponentHeight100, Theme::Light, scale) {
            Some(TokenValue::Length(v)) => v,
            _ => 32.0,
        }
    }

    #[must_use]
    pub fn corner_radius(&self, scale: Scale) -> f32 {
        match resolve(TokenName::CornerRadius100, Theme::Light, scale) {
            Some(TokenValue::Length(v)) => v,
            _ => 4.0,
        }
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::Navigation
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SidenavAction {
    Select(usize),
    SetHovered(Option<usize>),
    SetFocused(Option<usize>),
    SetActive(Option<usize>),
}

pub struct Sidenav;

impl Reducer for Sidenav {
    type State = SidenavState;
    type Action = SidenavAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            SidenavAction::Select(idx) => {
                if !state.disabled
                    && state.options.selection_mode != SideNavigationSelectionMode::None
                {
                    state.selected_index = Some(idx);
                }
            }
            SidenavAction::SetHovered(index) => state.hovered = index.filter(|_| !state.disabled),
            SidenavAction::SetFocused(index) => state.focused = index.filter(|_| !state.disabled),
            SidenavAction::SetActive(index) => state.active = index.filter(|_| !state.disabled),
        }
        Effect::none()
    }
}

use crate::view::{self, View};

/// アイコンだけのレールでの項目高さとアイコン寸法。
const RAIL_ITEM_H: f32 = 48.0;
const RAIL_ICON: f32 = 22.0;
const LABEL_ICON: f32 = 18.0;
const BADGE_H: f32 = 16.0;

fn badge_text(badge: Option<u32>) -> Option<String> {
    match badge {
        Some(count) if count > 99 => Some("99+".to_owned()),
        Some(count) if count > 0 => Some(count.to_string()),
        _ => None,
    }
}

fn badge_view(text: String, theme: Theme, scale: Scale) -> View {
    View::row()
        .height(BADGE_H)
        .min_width(BADGE_H)
        .pad_x(4.0)
        .align_center()
        .justify_center()
        .radius(BADGE_H)
        .fill(view::token_color(
            "accent-background-color-default",
            theme,
            scale,
        ))
        .with(View::text(text, 10.0, 700.0, view::white(theme, scale)))
}

impl SidenavState {
    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let fs = view::font(crate::common::Size::M, scale);
        let mut v = View::column().stretch();
        if !self.icon_only {
            v = v.min_width(200.0);
        }
        for (i, item) in self.items.iter().enumerate() {
            let selected = self.selected_index == Some(i);
            let state = view::Interaction::at(i, (self.hovered, self.focused, self.active))
                .when(!self.disabled);
            let ink = state.content_color(theme, scale, self.disabled);
            let badge = badge_text(item.badge);
            let mut row = View::row()
                .min_height(if self.icon_only {
                    RAIL_ITEM_H
                } else {
                    self.item_height(scale)
                })
                .align_center()
                .radius(self.corner_radius(scale))
                .fill(state.row_fill(selected, theme, scale))
                .border(view::RING_WIDTH, state.ring_color(theme, scale));
            if self.icon_only {
                row = row.justify_center();
                if let Some(icon) = item.icon {
                    let glyph = View::icon(icon, RAIL_ICON, ink);
                    let glyph = if let Some(text) = badge {
                        // バッジはアイコンの右上に重ねる。
                        let w = (text.len() as f32 * 6.0 + 8.0).max(BADGE_H);
                        View::boxed()
                            .size(RAIL_ICON, RAIL_ICON)
                            .with(glyph)
                            .with(badge_view(text, theme, scale).at(RAIL_ICON - w / 2.0, -6.0))
                    } else {
                        glyph
                    };
                    row = row.with(glyph);
                }
                // ホバーでラベルを右へ出す。不透明な面にし、項目高さの
                // 内側に収めて次の項目に重ならないようにする。
                if self.hovered == Some(i) && !self.disabled {
                    let tip_w = item
                        .label
                        .chars()
                        .map(|c| if (c as u32) < 0x1100 { 7.2 } else { 12.6 })
                        .sum::<f32>()
                        + 20.0;
                    let tip = View::row()
                        .width(tip_w)
                        .height(26.0)
                        .pad_x(10.0)
                        .align_center()
                        .justify_center()
                        .fill(view::gray(800, theme, scale))
                        .radius(6.0)
                        .shadow([0.0, 0.0, 0.0, 0.35], [0.0, 2.0], 8.0, 0.0)
                        .with(View::text(
                            item.label.clone(),
                            12.0,
                            600.0,
                            view::gray(50, theme, scale),
                        ))
                        .at(RAIL_ICON + 18.0, (RAIL_ITEM_H - 26.0) / 2.0);
                    // stretch が無いと行が自然寸法へ縮み、アイコンが左へずれる。
                    row = View::boxed()
                        .height(RAIL_ITEM_H)
                        .stretch()
                        .with(row)
                        .with(tip);
                }
            } else {
                row = row.pad_x(12.0 - view::RING_WIDTH).gap(10.0);
                if let Some(icon) = item.icon {
                    row = row.with(View::icon(icon, LABEL_ICON, ink));
                }
                row = row.with(View::text(
                    item.label.clone(),
                    fs,
                    if selected { 700.0 } else { 400.0 },
                    ink,
                ));
                if let Some(text) = badge {
                    row = row
                        .with(View::row().grow(1.0))
                        .with(badge_view(text, theme, scale));
                }
            }
            v = v.with(row);
        }
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rail(badge: Option<u32>) -> SidenavState {
        SidenavState::new().with_icon_only(true).with_item(
            SidenavItem::new("Tasks", "tasks")
                .with_icon(IconName::Add)
                .with_badge(badge),
        )
    }

    #[test]
    fn badge_only_when_count_positive() {
        let count = |badge| rail(badge).view(Theme::Dark, Scale::Desktop).node_count();
        assert_eq!(count(None), count(Some(0)));
        assert!(count(Some(3)) > count(None));
        assert_eq!(badge_text(Some(120)).as_deref(), Some("99+"));
    }

    #[test]
    fn hover_tooltip_does_not_shift_icon() {
        // ホバーでツールチップを重ねても、項目とアイコンの位置は動かない。
        let icon_rect = |state: &SidenavState| {
            // ホストが固定幅のレールへ収める形を再現する。
            let view = View::column()
                .width(64.0)
                .stretch()
                .with(state.view(Theme::Dark, Scale::Desktop));
            let measure = |run: &crate::view::TextRun| {
                [
                    f32::from(u16::try_from(run.text.chars().count()).unwrap_or(0)) * 8.0,
                    16.0,
                ]
            };
            let built = view.build(&measure).expect("build");
            let rects = contixion_layout::compute(&built.tree, [64.0, 200.0]).rects;
            rects
                .into_iter()
                .find(|r| r.width == RAIL_ICON && r.height == RAIL_ICON)
                .expect("icon rect")
        };
        let mut state = rail(None);
        let plain = icon_rect(&state);
        state.hovered = Some(0);
        assert_eq!(icon_rect(&state), plain);
    }

    #[test]
    fn icon_only_hides_label_until_hover() {
        let mut state = rail(None);
        let plain = state.view(Theme::Dark, Scale::Desktop).node_count();
        state.hovered = Some(0);
        assert!(state.view(Theme::Dark, Scale::Desktop).node_count() > plain);
    }
}
