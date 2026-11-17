//! Menu ウィジェット (SWC 準拠)。

use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_icons::IconName;
use contixion_tokens::{Scale, Theme, TokenName};

use crate::common::{resolve_color_or, resolve_length_or};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuItemData {
    pub label: String,
    pub disabled: bool,
    pub selected: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MenuState {
    pub items: Vec<MenuItemData>,
    pub selected_index: Option<usize>,
}

impl MenuState {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn item_height(&self, scale: Scale) -> f32 {
        resolve_length_or(
            Some(TokenName::ComponentHeight100),
            Theme::Light,
            scale,
            match scale {
                Scale::Desktop => 32.0,
                Scale::Mobile => 40.0,
            },
        )
    }

    #[must_use]
    pub fn content_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        resolve_color_or(
            Some(TokenName::NeutralContentColorDefault),
            theme,
            scale,
            [0.15, 0.15, 0.15, 1.0],
        )
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::Menu
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MenuAction {
    Select(usize),
    AddItem(String),
}

#[derive(Debug, Default, Clone, Copy)]
pub struct Menu;

impl Reducer for Menu {
    type State = MenuState;
    type Action = MenuAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            MenuAction::Select(idx) => {
                if state.items.get(idx).is_some_and(|item| !item.disabled) {
                    state.selected_index = Some(idx);
                    for (i, item) in state.items.iter_mut().enumerate() {
                        item.selected = i == idx;
                    }
                } else if state.items.is_empty() {
                    state.selected_index = Some(idx);
                }
            }
            MenuAction::AddItem(label) => {
                state.items.push(MenuItemData {
                    label,
                    disabled: false,
                    selected: false,
                });
            }
        }
        Effect::none()
    }
}

use crate::view::{self, View};

impl MenuState {
    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let item_height = self.item_height(scale);
        let fs = view::font(crate::common::Size::M, scale);
        let accent = view::accent_color(theme, scale);
        let mut v = view::surface(theme, scale)
            .min_size(180.0, 8.0)
            .pad_y(4.0)
            .stretch();
        for (i, item) in self.items.iter().enumerate() {
            let color = view::content_color(theme, scale, item.disabled);
            let mut row = View::row()
                .min_height(item_height)
                .pad_x(12.0)
                .gap(8.0)
                .align_center()
                .with(View::text(item.label.clone(), fs, 400.0, color).grow(1.0));
            if item.selected || self.selected_index == Some(i) {
                row = row.with(View::icon(IconName::Checkmark, fs * 1.2, accent));
            }
            v = v.with(row);
        }
        v
    }
}
