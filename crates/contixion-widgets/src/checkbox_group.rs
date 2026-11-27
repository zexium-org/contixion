//! `CheckboxGroup` ウィジェット (SDD `checkbox-group` 準拠)。ラベルと補助文を持つ `Checkbox` の並び。
//!
//! 各項目は独立して切り替わり (`Checkbox` の規則: 無効と read-only は `Toggle` を無視する)、グループは束ねない。
//! 無効と `is_error` は項目へ引き継ぎ、`is_error` は補助文を `error_message` へ替える。
//! 大きさは SDD にないため `M` 固定。無効のとき `SetDisabled` 以外は無視する。

use std::ops::{Deref, DerefMut};

use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_design_data::components::{
    CheckboxGroupLabelPosition, CheckboxGroupOptions, CheckboxGroupOrientation,
};

use crate::checkbox::{Checkbox, CheckboxAction, CheckboxState};
use crate::common::Size;
use crate::labelled::{Caption, labelled};
use crate::tokens::{Scale, Theme};
use crate::view::View;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CheckboxGroupState {
    pub options: CheckboxGroupOptions,
    pub items: Vec<CheckboxState>,
}

impl Deref for CheckboxGroupState {
    type Target = CheckboxGroupOptions;

    fn deref(&self) -> &Self::Target {
        &self.options
    }
}

impl DerefMut for CheckboxGroupState {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.options
    }
}

impl CheckboxGroupState {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn with_label(mut self, label: impl Into<String>) -> Self {
        self.options.label = Some(label.into());
        self
    }

    #[must_use]
    pub fn with_item(mut self, label: impl Into<String>) -> Self {
        self.items.push(CheckboxState::new(label));
        self
    }

    #[must_use]
    pub fn with_item_state(mut self, item: CheckboxState) -> Self {
        self.items.push(item);
        self
    }

    /// 選択中の項目の添字。
    #[must_use]
    pub fn selected(&self) -> Vec<usize> {
        self.items
            .iter()
            .enumerate()
            .filter_map(|(index, item)| item.options.is_selected.then_some(index))
            .collect()
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::Group
    }

    #[must_use]
    pub const fn is_horizontal(&self) -> bool {
        matches!(
            self.options.orientation,
            CheckboxGroupOrientation::Horizontal
        )
    }

    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let items = self.items.iter().map(|item| {
            let mut item = item.clone();
            item.options.is_disabled |= self.options.is_disabled;
            item.options.is_error |= self.options.is_error;
            item.view(theme, scale)
        });
        let body = if self.is_horizontal() {
            View::row().gap(20.0)
        } else {
            View::column()
        }
        .with_all(items);
        labelled(
            &Caption {
                label: self.options.label.as_deref(),
                hide_label: false,
                side: matches!(
                    self.options.label_position,
                    CheckboxGroupLabelPosition::Side
                ),
                required: self.options.is_required,
                disabled: self.options.is_disabled,
                invalid: self.options.is_error,
                size: Size::M,
                description: self.options.description.as_deref(),
                error_message: self.options.error_message.as_deref(),
            },
            body,
            theme,
            scale,
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CheckboxGroupAction {
    /// 範囲外は無視する。切り替えは `Checkbox` の規則に従う。
    Toggle(usize),
    /// 範囲外と操作できない項目は `None` にする。
    SetHovered(Option<usize>),
    SetActive(Option<usize>),
    /// 範囲外は `None` にする。
    SetFocused(Option<usize>),
    SetDisabled(bool),
}

#[derive(Debug, Default, Clone, Copy)]
pub struct CheckboxGroup;

impl Reducer for CheckboxGroup {
    type State = CheckboxGroupState;
    type Action = CheckboxGroupAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        let group_disabled = state.options.is_disabled;
        match action {
            CheckboxGroupAction::SetDisabled(disabled) => {
                state.options.is_disabled = disabled;
                if disabled {
                    for item in &mut state.items {
                        item.hovered = false;
                        item.active = false;
                    }
                }
            }
            _ if group_disabled => {}
            CheckboxGroupAction::Toggle(index) => {
                if let Some(item) = state.items.get_mut(index) {
                    Checkbox.reduce(item, CheckboxAction::Toggle);
                }
            }
            CheckboxGroupAction::SetHovered(index) => {
                for (i, item) in state.items.iter_mut().enumerate() {
                    item.hovered = Some(i) == index && !item.options.is_disabled;
                }
            }
            CheckboxGroupAction::SetActive(index) => {
                for (i, item) in state.items.iter_mut().enumerate() {
                    item.active = Some(i) == index && !item.options.is_disabled;
                }
            }
            CheckboxGroupAction::SetFocused(index) => {
                for (i, item) in state.items.iter_mut().enumerate() {
                    item.focused = Some(i) == index;
                }
            }
        }
        Effect::none()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state() -> CheckboxGroupState {
        CheckboxGroupState::new()
            .with_item("A")
            .with_item("B")
            .with_item("C")
    }

    #[test]
    fn items_toggle_independently() {
        let mut state = state();
        CheckboxGroup.reduce(&mut state, CheckboxGroupAction::Toggle(0));
        CheckboxGroup.reduce(&mut state, CheckboxGroupAction::Toggle(2));
        assert_eq!(state.selected(), vec![0, 2]);
        CheckboxGroup.reduce(&mut state, CheckboxGroupAction::Toggle(0));
        assert_eq!(state.selected(), vec![2]);
        CheckboxGroup.reduce(&mut state, CheckboxGroupAction::Toggle(9));
        assert_eq!(state.selected(), vec![2]);
    }

    #[test]
    fn disabled_and_read_only_items_do_not_toggle() {
        let mut disabled = CheckboxState::new("A");
        disabled.options.is_disabled = true;
        let mut read_only = CheckboxState::new("B");
        read_only.options.is_read_only = true;
        let mut state = CheckboxGroupState::new()
            .with_item_state(disabled)
            .with_item_state(read_only);
        CheckboxGroup.reduce(&mut state, CheckboxGroupAction::Toggle(0));
        CheckboxGroup.reduce(&mut state, CheckboxGroupAction::Toggle(1));
        assert_eq!(state.selected(), Vec::<usize>::new());
    }

    #[test]
    fn disabled_group_ignores_everything_but_enable() {
        let mut state = state();
        CheckboxGroup.reduce(&mut state, CheckboxGroupAction::SetDisabled(true));
        CheckboxGroup.reduce(&mut state, CheckboxGroupAction::Toggle(0));
        CheckboxGroup.reduce(&mut state, CheckboxGroupAction::SetHovered(Some(0)));
        assert!(state.selected().is_empty() && !state.items.iter().any(|item| item.hovered));
        CheckboxGroup.reduce(&mut state, CheckboxGroupAction::SetDisabled(false));
        CheckboxGroup.reduce(&mut state, CheckboxGroupAction::Toggle(0));
        assert_eq!(state.selected(), vec![0]);
    }

    #[test]
    fn focus_is_roving_single() {
        let mut state = state();
        CheckboxGroup.reduce(&mut state, CheckboxGroupAction::SetFocused(Some(1)));
        CheckboxGroup.reduce(&mut state, CheckboxGroupAction::SetFocused(Some(2)));
        assert_eq!(
            state
                .items
                .iter()
                .map(|item| item.focused)
                .collect::<Vec<_>>(),
            [false, false, true]
        );
    }
}
