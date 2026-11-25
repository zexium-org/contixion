//! Breadcrumbs ウィジェット (SDD 準拠)。
//!
//! SDD の `items`, `is_multiline`, `size`, `is_truncated`, `size_override` は未対応。`separator` だけを描画に反映する。

use std::ops::{Deref, DerefMut};

use crate::common::resolve_color_or;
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
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BreadcrumbsAction {
    Select(usize),
    SetCompact(bool),
    SetHovered(Option<usize>),
    SetFocused(Option<usize>),
    SetActive(Option<usize>),
    SetDropTarget(Option<usize>),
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
                }
            }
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
        let current = self.content_color(theme, scale);
        let subdued = view::subdued_color(theme, scale);
        let last = self.items.len().saturating_sub(1);
        let mut v = View::row()
            .min_height(self.height(scale))
            .gap(8.0)
            .align_center();
        for (i, item) in self.items.iter().enumerate() {
            if i > 0 && self.options.separator == BreadcrumbsSeparator::Chevron {
                v = v.with(View::icon(IconName::ChevronRight, fs * 1.2, subdued));
            }
            let (weight, color) = if i == last {
                (700.0, current)
            } else {
                (400.0, subdued)
            };
            v = v.with(View::text(item.label.clone(), fs, weight, color));
        }
        v
    }
}
