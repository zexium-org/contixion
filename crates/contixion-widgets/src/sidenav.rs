//! Sidenav ウィジェット。

use crate::common::resolve_color_or;
use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_tokens::{Scale, Theme, TokenName, TokenValue, resolve};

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
    pub items: Vec<SidenavItem>,
    pub selected_index: Option<usize>,
    pub disabled: bool,
}

impl SidenavState {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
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
    pub fn hover_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        resolve_color_or(
            Some(TokenName::NeutralContentColorHover),
            theme,
            scale,
            [0.07, 0.07, 0.07, 1.0],
        )
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::Navigation
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SidenavAction {
    Select(usize),
}

pub struct Sidenav;

impl Reducer for Sidenav {
    type State = SidenavState;
    type Action = SidenavAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            SidenavAction::Select(idx) => {
                if !state.disabled {
                    state.selected_index = Some(idx);
                }
            }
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
            v = v.with(
                View::row()
                    .min_height(self.item_height(scale))
                    .pad_x(12.0)
                    .align_center()
                    .radius(self.corner_radius(scale))
                    .fill(if selected {
                        view::gray(200, theme, scale)
                    } else {
                        view::CLEAR
                    })
                    .with(View::text(
                        item.label.clone(),
                        fs,
                        if selected { 700.0 } else { 400.0 },
                        view::content_color(theme, scale, self.disabled),
                    )),
            );
        }
        v
    }
}
