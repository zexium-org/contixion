//! `ButtonGroup` ウィジェット (SWC)。`Button` の並び。選択を持たない。
//!
//! 間隔 (SWC 1.12.6 `spectrum-button-group.css`): `spacing-300`。`size = s` のみ `spacing-200`。縦横で同じ値。

use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_tokens::{Scale, Theme, token_by_name};

use crate::button::{Button, ButtonAction, ButtonState};
use crate::common::{Size, resolve_length_or};
use crate::view::View;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ButtonGroupState {
    pub items: Vec<ButtonState>,
    pub size: Size,
    pub vertical: bool,
}

impl ButtonGroupState {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn with_item(mut self, item: ButtonState) -> Self {
        self.items.push(item);
        self
    }

    #[must_use]
    pub fn gap(&self, scale: Scale) -> f32 {
        let (name, fallback) = match self.size {
            Size::S => ("spacing-200", 12.0),
            Size::M | Size::L | Size::XL => ("spacing-300", 16.0),
        };
        resolve_length_or(token_by_name(name), Theme::Light, scale, fallback)
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::Group
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ButtonGroupAction {
    /// 項目の hover / focus / active。`Click` は状態を変えない。
    Item { index: usize, action: ButtonAction },
}

#[derive(Debug, Default, Clone, Copy)]
pub struct ButtonGroup;

impl Reducer for ButtonGroup {
    type State = ButtonGroupState;
    type Action = ButtonGroupAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        let ButtonGroupAction::Item { index, action } = action;
        if let Some(item) = state.items.get_mut(index) {
            let _ = Button.reduce(item, action);
        }
        Effect::none()
    }
}

impl ButtonGroupState {
    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let items = self.items.iter().map(|item| {
            let mut button = item.clone();
            button.size = self.size;
            button.view(theme, scale)
        });
        let group = if self.vertical {
            View::column()
        } else {
            View::row()
        };
        group.gap(self.gap(scale)).with_all(items)
    }
}
