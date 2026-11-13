//! Menu ウィジェット (SWC 準拠)。

use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_layout::{AUTO, Axis, LayoutKind, LayoutNode, Paint};
use contixion_tokens::{Scale, Theme, TokenName};

use crate::common::{resolve_color_or, resolve_length_or};

#[derive(Debug, Clone, PartialEq)]
pub struct MenuItemData {
    pub label: String,
    pub disabled: bool,
    pub selected: bool,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct MenuState {
    pub items: Vec<MenuItemData>,
    pub selected_index: Option<usize>,
}

impl MenuState {
    pub fn new() -> Self {
        Self::default()
    }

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

    pub fn content_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        resolve_color_or(
            Some(TokenName::NeutralContentColorDefault),
            theme,
            scale,
            [0.15, 0.15, 0.15, 1.0],
        )
    }

    pub fn role(&self) -> Role {
        Role::Menu
    }

    pub fn layout_node(&self) -> LayoutNode {
        LayoutNode {
            kind: LayoutKind::Box as u32,
            axis: Axis::Column as u32,
            size: [AUTO, AUTO],
            ..LayoutNode::default()
        }
    }

    pub fn paint(&self, theme: Theme, scale: Scale) -> Paint {
        Paint::solid(self.content_color(theme, scale))
    }
}

#[derive(Debug, Clone, PartialEq)]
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
                if idx < state.items.len() && !state.items[idx].disabled {
                    state.selected_index = Some(idx);
                    for (i, item) in state.items.iter_mut().enumerate() {
                        item.selected = i == idx;
                    }
                } else if state.items.is_empty() {
                    // 空メニューでの選択状態記録
                    state.selected_index = Some(idx);
                }
                Effect::none()
            }
            MenuAction::AddItem(label) => {
                state.items.push(MenuItemData {
                    label,
                    disabled: false,
                    selected: false,
                });
                Effect::none()
            }
        }
    }
}
