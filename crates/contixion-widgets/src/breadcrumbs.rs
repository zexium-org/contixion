//! Breadcrumbs (SDD). SDD `items`, `is_multiline`, `size` and `size_override` are unsupported.
//!
//! When truncated, an ellipsis button opens a menu of hidden items. The host supplies width and
//! text measurement via `fit` or `view_with`; before that, only the last item shows.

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

const PROBE: f32 = 16_384.0;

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
    pub drop_target: Option<usize>,
    pub is_open: bool,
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

    fn effective_hidden(&self) -> usize {
        if !self.options.is_truncated || self.items.len() <= 1 {
            0
        } else if self.hidden_count == 0 {
            self.items.len() - 1
        } else {
            self.hidden_count.min(self.items.len() - 1)
        }
    }

    /// Keeps at least the last item visible; NaN width counts as 0.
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
        // The largest k such that the last k items plus the ellipsis fit, at least 1.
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

    #[must_use]
    pub const fn aria_expanded(&self) -> bool {
        self.is_open
    }

    #[must_use]
    pub const fn aria_haspopup(&self) -> &'static str {
        "menu"
    }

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
    ToggleTruncatedMenu,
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
mod tests;
