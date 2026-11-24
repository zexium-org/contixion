//! `ButtonGroup` ウィジェット (SDD 準拠)。`Button` の並び。選択を持たない。
//!
//! 間隔: `spacing-300`。`size = s` のみ `spacing-200`。縦横で同じ値。

use std::ops::{Deref, DerefMut};

use crate::tokens::{Scale, Theme, token_by_name};
use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_design_data::components::{
    ButtonGroupOptions, ButtonGroupOrientation, ButtonGroupPart, ButtonGroupSize,
};

use crate::button::{Button, ButtonAction, ButtonState};
use crate::common::{Size, impl_size_conversions, resolve_length_or};
use crate::view::View;

impl_size_conversions!(ButtonGroupSize);

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ButtonGroupState {
    pub options: ButtonGroupOptions,
    pub items: Vec<ButtonState>,
}

impl Deref for ButtonGroupState {
    type Target = ButtonGroupOptions;
    fn deref(&self) -> &Self::Target {
        &self.options
    }
}

impl DerefMut for ButtonGroupState {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.options
    }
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
    pub const fn with_vertical(mut self, vertical: bool) -> Self {
        self.options.orientation = if vertical {
            ButtonGroupOrientation::Vertical
        } else {
            ButtonGroupOrientation::Horizontal
        };
        self
    }

    #[must_use]
    pub fn gap(&self, scale: Scale) -> f32 {
        let (name, fallback) = match self.options.size {
            ButtonGroupSize::S => ("spacing-200", 12.0),
            ButtonGroupSize::M | ButtonGroupSize::L | ButtonGroupSize::Xl => ("spacing-300", 16.0),
        };
        resolve_length_or(token_by_name(name), Theme::Light, scale, fallback)
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::Group
    }

    #[must_use]
    pub const fn accesskit_role(&self) -> Role {
        Role::Group
    }

    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let gap = self.gap(scale);
        let mut group = if matches!(self.options.orientation, ButtonGroupOrientation::Vertical) {
            View::column().gap(gap)
        } else {
            View::row().gap(gap)
        }
        .target(ButtonGroupPart::Container as u32);
        for item in &self.items {
            let mut derived = item.clone();
            derived.options.size = Size::from(self.options.size).into();
            group = group.with(derived.view(theme, scale));
        }
        group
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
