//! Tabs ウィジェット (SDD 準拠)。
//!
//! SDD の `items` は `items` が保持する。

use std::ops::{Deref, DerefMut};

use crate::common::resolve_color_or;
use crate::tokens::{Scale, Theme, TokenName, TokenValue, resolve};
use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_design_data::components::{TabsOptions, TabsOrientation};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TabItem {
    pub label: String,
    pub disabled: bool,
}

impl TabItem {
    #[must_use]
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            disabled: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TabsState {
    pub options: TabsOptions,
    pub items: Vec<TabItem>,
    pub selected_index: usize,
    pub compact: bool,
    pub quiet: bool,
    pub focused: Option<usize>,
}

impl Deref for TabsState {
    type Target = TabsOptions;
    fn deref(&self) -> &Self::Target {
        &self.options
    }
}

impl DerefMut for TabsState {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.options
    }
}

impl TabsState {
    #[must_use]
    pub fn is_vertical(&self) -> bool {
        self.options.orientation == TabsOrientation::Vertical
    }

    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn item_height(&self, scale: Scale) -> f32 {
        let tok = if self.compact {
            TokenName::TabItemCompactHeightMedium
        } else {
            TokenName::TabItemHeightMedium
        };
        match resolve(tok, Theme::Light, scale) {
            Some(TokenValue::Length(v)) => v,
            _ => 48.0,
        }
    }

    #[must_use]
    pub fn indicator_thickness(&self, scale: Scale) -> f32 {
        match resolve(
            TokenName::TabSelectionIndicatorThickness,
            Theme::Light,
            scale,
        ) {
            Some(TokenValue::Length(v)) => v,
            _ => 2.0,
        }
    }

    #[must_use]
    pub(crate) fn accent_color(theme: Theme, scale: Scale) -> [f32; 4] {
        resolve_color_or(
            Some(TokenName::AccentContentColorDefault),
            theme,
            scale,
            [0.23, 0.39, 0.98, 1.0],
        )
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::TabList
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TabsAction {
    SelectTab(usize),
    SetCompact(bool),
    /// 無効な項目と範囲外は `None` にする。
    SetFocused(Option<usize>),
}

pub struct Tabs;

impl Reducer for Tabs {
    type State = TabsState;
    type Action = TabsAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            TabsAction::SelectTab(idx) => {
                state.selected_index = idx;
            }
            TabsAction::SetCompact(c) => {
                state.compact = c;
            }
            TabsAction::SetFocused(index) => {
                state.focused =
                    index.filter(|&i| state.items.get(i).is_some_and(|tab| !tab.disabled));
            }
        }
        Effect::none()
    }
}

use crate::view::{self, View};

impl TabsState {
    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let fs = view::font(crate::common::Size::M, scale);
        let accent = Self::accent_color(theme, scale);
        let thickness = self.indicator_thickness(scale);
        let vertical = self.is_vertical();
        let mut list = if vertical {
            View::column()
        } else {
            View::row()
        }
        .gap(24.0 - view::RING_WIDTH - view::RING_WIDTH);
        for (i, item) in self.items.iter().enumerate() {
            let selected = i == self.selected_index;
            let color = if item.disabled {
                view::content_color(theme, scale, true)
            } else if selected {
                view::content_color(theme, scale, false)
            } else {
                view::subdued_color(theme, scale)
            };
            let ring = if self.focused == Some(i) {
                view::token_color("focus-indicator-color", theme, scale)
            } else {
                view::CLEAR
            };
            let label = View::row()
                .min_height(self.item_height(scale))
                .align_center()
                .radius(4.0)
                .border(view::RING_WIDTH, ring)
                .with(View::text(
                    item.label.clone(),
                    fs,
                    if selected { 700.0 } else { 400.0 },
                    color,
                ));
            let indicator = if selected { accent } else { view::CLEAR };
            list = list.with(if vertical {
                View::row()
                    .gap(12.0)
                    .with(View::boxed().width(thickness).fill(indicator))
                    .with(label)
            } else {
                View::column()
                    .stretch()
                    .with(label)
                    .with(View::boxed().height(thickness).fill(indicator))
            });
        }
        if vertical || self.quiet {
            return list;
        }
        View::column().stretch().with(list).with(
            View::boxed()
                .height(thickness)
                .fill(view::gray(200, theme, scale)),
        )
    }
}
