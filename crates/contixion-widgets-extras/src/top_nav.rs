//! `TopNav` ウィジェット。

use crate::common::resolve_color_or;
use crate::tokens::{Scale, Theme, TokenName, TokenValue, resolve};
use accesskit::Role;
use contixion_core::{Effect, Reducer};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TopNavItem {
    pub label: String,
    pub href: Option<String>,
}

impl TopNavItem {
    #[must_use]
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            href: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TopNavState {
    pub items: Vec<TopNavItem>,
    pub selected_index: Option<usize>,
    /// 偽なら下辺に区切り線を引く。
    pub quiet: bool,
}

impl TopNavState {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn with_item(mut self, item: TopNavItem) -> Self {
        self.items.push(item);
        self
    }

    #[must_use]
    pub fn with_items(mut self, items: impl IntoIterator<Item = TopNavItem>) -> Self {
        self.items = items.into_iter().collect();
        self
    }

    #[must_use]
    pub const fn with_selected_index(mut self, index: usize) -> Self {
        self.selected_index = Some(index);
        self
    }

    #[must_use]
    pub const fn with_quiet(mut self, quiet: bool) -> Self {
        self.quiet = quiet;
        self
    }

    #[must_use]
    pub fn item_height(&self, scale: Scale) -> f32 {
        match resolve(TokenName::TabItemHeightMedium, Theme::Light, scale) {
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
        Role::Navigation
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TopNavAction {
    Select(usize),
}

pub struct TopNav;

impl Reducer for TopNav {
    type State = TopNavState;
    type Action = TopNavAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            TopNavAction::Select(idx) => {
                state.selected_index = Some(idx);
            }
        }
        Effect::none()
    }
}

use crate::view::{self, View};

impl TopNavState {
    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let fs = view::font(crate::common::Size::M, scale);
        let accent = Self::accent_color(theme, scale);
        let thickness = self.indicator_thickness(scale);
        let mut list = View::row().gap(24.0);
        for (i, item) in self.items.iter().enumerate() {
            let selected = self.selected_index == Some(i);
            let color = if selected {
                view::content_color(theme, scale, false)
            } else {
                view::subdued_color(theme, scale)
            };
            list = list.with(
                View::column()
                    .stretch()
                    .with(
                        View::row()
                            .min_height(self.item_height(scale))
                            .align_center()
                            .with(View::text(
                                item.label.clone(),
                                fs,
                                if selected { 700.0 } else { 400.0 },
                                color,
                            )),
                    )
                    .with(View::boxed().height(thickness).fill(if selected {
                        accent
                    } else {
                        view::CLEAR
                    })),
            );
        }
        if self.quiet {
            list
        } else {
            list.border_bottom(thickness, view::gray(200, theme, scale))
        }
    }
}
