//! Sidenav ウィジェット (SDD `side-navigation` 準拠)。
//!
//! `selection_mode` が `None` のとき選択を受け付けない。`Multiple` は未対応 (単一選択として動く)。

use std::ops::{Deref, DerefMut};

use crate::tokens::{Scale, Theme, TokenName, TokenValue, resolve};
use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_design_data::components::{SideNavigationOptions, SideNavigationSelectionMode};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SidenavItem {
    pub label: String,
    pub value: String,
}

impl SidenavItem {
    #[must_use]
    pub fn new(label: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            value: value.into(),
        }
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

impl SidenavState {
    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let fs = view::font(crate::common::Size::M, scale);
        let mut v = View::column().min_width(200.0).stretch();
        for (i, item) in self.items.iter().enumerate() {
            let selected = self.selected_index == Some(i);
            let state = view::Interaction::at(i, (self.hovered, self.focused, self.active))
                .when(!self.disabled);
            v = v.with(
                View::row()
                    .min_height(self.item_height(scale))
                    .pad_x(12.0 - view::RING_WIDTH)
                    .align_center()
                    .radius(self.corner_radius(scale))
                    .fill(state.row_fill(selected, theme, scale))
                    .border(view::RING_WIDTH, state.ring_color(theme, scale))
                    .with(View::text(
                        item.label.clone(),
                        fs,
                        if selected { 700.0 } else { 400.0 },
                        state.content_color(theme, scale, self.disabled),
                    )),
            );
        }
        v
    }
}
