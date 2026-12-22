//! `RadioGroup` ウィジェット (SDD `radio-group` 準拠)。ラベルと補助文を持つ `Radio` の並び。
//!
//! 選択は 1 つだけ。矢印キー (SDD の `arrowOrder`) は、下と右が次、上と左が前で、水平かつ右から左 (`Rtl`) のときだけ
//! 左右を入れ替える。移動は操作できる項目を巡って折り返し、移動先を選択する (SDD `radio-button` の
//! `navigate-next` / `navigate-previous`)。Space は焦点の項目を選ぶ。
//! 大きさ・強調・無効は項目へ引き継ぐ。`is_error` は補助文を `error_message` へ替え、
//! 項目の輪も否定色にする (項目自身の `is_error` との論理和)。
//! 無効のとき `SetDisabled` 以外は無視する。

use std::ops::{Deref, DerefMut};

use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_design_data::components::{
    RadioButtonSize, RadioGroupLabelPosition, RadioGroupOptions, RadioGroupOrientation,
};
use contixion_input::Key;

use crate::common::Size;
use crate::labelled::{Caption, labelled};
use crate::radio::RadioState;
use crate::tokens::{Scale, Theme};
use crate::view::View;

/// 文字の向き。SDD の `direction`。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TextDirection {
    #[default]
    Ltr,
    Rtl,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RadioGroupState {
    pub options: RadioGroupOptions,
    pub items: Vec<RadioState>,
    pub direction: TextDirection,
}

impl Deref for RadioGroupState {
    type Target = RadioGroupOptions;

    fn deref(&self) -> &Self::Target {
        &self.options
    }
}

impl DerefMut for RadioGroupState {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.options
    }
}

impl RadioGroupState {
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
        self.items.push(RadioState::new(label));
        self
    }

    #[must_use]
    pub fn with_item_state(mut self, item: RadioState) -> Self {
        self.items.push(item);
        self
    }

    #[must_use]
    pub fn with_selected(mut self, index: usize) -> Self {
        self.select(index);
        self
    }

    /// 選択中の項目の添字。
    #[must_use]
    pub fn selected(&self) -> Option<usize> {
        self.items.iter().position(|item| item.options.is_selected)
    }

    /// 焦点のある項目の添字。
    #[must_use]
    pub fn focused(&self) -> Option<usize> {
        self.items.iter().position(|item| item.focused)
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::RadioGroup
    }

    #[must_use]
    pub const fn is_horizontal(&self) -> bool {
        matches!(self.options.orientation, RadioGroupOrientation::Horizontal)
    }

    /// SDD の `arrowOrder`。水平かつ `Rtl` のとき左右の矢印が入れ替わる。
    #[must_use]
    pub fn is_arrow_order_mirrored(&self) -> bool {
        self.is_horizontal() && self.direction == TextDirection::Rtl
    }

    fn step(&self) -> Size {
        Size::from(self.options.size)
    }

    fn enabled(&self, index: usize) -> bool {
        !self.options.is_disabled
            && self
                .items
                .get(index)
                .is_some_and(|item| !item.options.is_disabled)
    }

    fn select(&mut self, index: usize) {
        if self.enabled(index) {
            for (i, item) in self.items.iter_mut().enumerate() {
                item.options.is_selected = i == index;
            }
        }
    }

    fn focus(&mut self, index: Option<usize>) {
        for (i, item) in self.items.iter_mut().enumerate() {
            item.focused = Some(i) == index;
        }
    }

    /// `from` の次 (前) の操作できる項目。端は折り返す。
    fn neighbor(&self, from: Option<usize>, forward: bool) -> Option<usize> {
        let len = self.items.len();
        let start = from.unwrap_or_else(|| if forward { len.saturating_sub(1) } else { 0 });
        (1..=len)
            .map(|n| {
                if forward {
                    (start + n) % len
                } else {
                    (start + len - n) % len
                }
            })
            .find(|&index| self.enabled(index))
    }

    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let size = self.step();
        let items = self.items.iter().map(|item| {
            let mut item = item.clone();
            item.options.size = RadioButtonSize::from(size);
            item.options.is_emphasized = self.options.is_emphasized;
            item.options.is_error |= self.options.is_error;
            item.options.is_disabled |= self.options.is_disabled;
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
                side: matches!(self.options.label_position, RadioGroupLabelPosition::Side),
                required: self.options.is_required,
                disabled: self.options.is_disabled,
                invalid: self.options.is_error,
                size,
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
pub enum RadioGroupAction {
    /// 操作できない項目と範囲外は無視する。
    Select(usize),
    /// 範囲外と操作できない項目は `None` にする。
    SetHovered(Option<usize>),
    SetActive(Option<usize>),
    /// 範囲外は `None` にする。
    SetFocused(Option<usize>),
    Key(Key),
    SetDirection(TextDirection),
    SetError(bool),
    SetDisabled(bool),
}

#[derive(Debug, Default, Clone, Copy)]
pub struct RadioGroup;

impl Reducer for RadioGroup {
    type State = RadioGroupState;
    type Action = RadioGroupAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            RadioGroupAction::SetDisabled(disabled) => {
                state.options.is_disabled = disabled;
                if disabled {
                    for item in &mut state.items {
                        item.hovered = false;
                        item.active = false;
                    }
                }
            }
            RadioGroupAction::SetDirection(direction) => state.direction = direction,
            RadioGroupAction::SetError(error) => state.options.is_error = error,
            _ if state.options.is_disabled => {}
            RadioGroupAction::Select(index) => state.select(index),
            RadioGroupAction::SetHovered(index) => {
                let target = index.filter(|&i| state.enabled(i));
                for (i, item) in state.items.iter_mut().enumerate() {
                    item.hovered = Some(i) == target;
                }
            }
            RadioGroupAction::SetActive(index) => {
                let target = index.filter(|&i| state.enabled(i));
                for (i, item) in state.items.iter_mut().enumerate() {
                    item.active = Some(i) == target;
                }
            }
            RadioGroupAction::SetFocused(index) => {
                state.focus(index.filter(|&i| i < state.items.len()));
            }
            RadioGroupAction::Key(key) => {
                let mirrored = state.is_arrow_order_mirrored();
                let forward = match key {
                    Key::ArrowDown => Some(true),
                    Key::ArrowUp => Some(false),
                    Key::ArrowRight => Some(!mirrored),
                    Key::ArrowLeft => Some(mirrored),
                    _ => None,
                };
                match (forward, key) {
                    (Some(forward), _) => {
                        let from = state.focused().or_else(|| state.selected());
                        if let Some(next) = state.neighbor(from, forward) {
                            state.focus(Some(next));
                            state.select(next);
                        }
                    }
                    (None, Key::Character(' ')) => {
                        if let Some(index) = state.focused() {
                            state.select(index);
                        }
                    }
                    (None, _) => {}
                }
            }
        }
        Effect::none()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state() -> RadioGroupState {
        let mut disabled = RadioState::new("B");
        disabled.options.is_disabled = true;
        RadioGroupState::new()
            .with_item("A")
            .with_item_state(disabled)
            .with_item("C")
    }

    fn key(state: &mut RadioGroupState, key: Key) {
        RadioGroup.reduce(state, RadioGroupAction::Key(key));
    }

    #[test]
    fn select_keeps_one_selected_and_skips_disabled() {
        let mut state = state();
        RadioGroup.reduce(&mut state, RadioGroupAction::Select(0));
        RadioGroup.reduce(&mut state, RadioGroupAction::Select(2));
        assert_eq!(state.selected(), Some(2));
        RadioGroup.reduce(&mut state, RadioGroupAction::Select(1));
        assert_eq!(state.selected(), Some(2));
    }

    #[test]
    fn arrow_navigation_selects_and_wraps() {
        let mut state = state().with_selected(0);
        key(&mut state, Key::ArrowDown);
        assert_eq!((state.focused(), state.selected()), (Some(2), Some(2)));
        key(&mut state, Key::ArrowDown);
        assert_eq!(state.selected(), Some(0));
        key(&mut state, Key::ArrowUp);
        assert_eq!(state.selected(), Some(2));
    }

    #[test]
    fn left_right_follow_natural_order_by_default() {
        let mut state = state().with_selected(0);
        key(&mut state, Key::ArrowRight);
        assert_eq!(state.selected(), Some(2));
        key(&mut state, Key::ArrowLeft);
        assert_eq!(state.selected(), Some(0));
    }

    #[test]
    fn horizontal_rtl_mirrors_left_right_only() {
        let mut state = state().with_selected(0);
        state.options.orientation = RadioGroupOrientation::Horizontal;
        RadioGroup.reduce(
            &mut state,
            RadioGroupAction::SetDirection(TextDirection::Rtl),
        );
        assert!(state.is_arrow_order_mirrored());
        key(&mut state, Key::ArrowLeft);
        assert_eq!(state.selected(), Some(2));
        key(&mut state, Key::ArrowDown);
        assert_eq!(state.selected(), Some(0));
    }

    #[test]
    fn vertical_rtl_is_not_mirrored() {
        let mut state = state();
        state.options.orientation = RadioGroupOrientation::Vertical;
        RadioGroup.reduce(
            &mut state,
            RadioGroupAction::SetDirection(TextDirection::Rtl),
        );
        assert!(!state.is_arrow_order_mirrored());
    }

    #[test]
    fn space_selects_focused() {
        let mut state = state();
        RadioGroup.reduce(&mut state, RadioGroupAction::SetFocused(Some(2)));
        key(&mut state, Key::Character(' '));
        assert_eq!(state.selected(), Some(2));
    }

    #[test]
    fn disabled_group_ignores_everything_but_enable_and_direction() {
        let mut state = state();
        RadioGroup.reduce(&mut state, RadioGroupAction::SetDisabled(true));
        RadioGroup.reduce(&mut state, RadioGroupAction::Select(0));
        key(&mut state, Key::ArrowDown);
        assert_eq!(state.selected(), None);
        RadioGroup.reduce(
            &mut state,
            RadioGroupAction::SetDirection(TextDirection::Rtl),
        );
        assert_eq!(state.direction, TextDirection::Rtl);
    }

    #[test]
    fn error_propagates_to_item_rings() {
        fn ring_fills(view: &View, out: &mut Vec<[f32; 4]>) {
            out.push(view.paint.border_color);
            for child in &view.children {
                ring_fills(child, out);
            }
        }
        let mut state = state().with_selected(0);
        let mut before = Vec::new();
        ring_fills(&state.view(Theme::Light, Scale::Desktop), &mut before);
        RadioGroup.reduce(&mut state, RadioGroupAction::SetError(true));
        assert!(state.options.is_error);
        let mut after = Vec::new();
        ring_fills(&state.view(Theme::Light, Scale::Desktop), &mut after);
        // 項目自身の状態は書き換えず、描画のときだけ引き継ぐ。
        assert!(state.items.iter().all(|item| !item.options.is_error));
        assert_ne!(before, after);
        RadioGroup.reduce(&mut state, RadioGroupAction::SetError(false));
        let mut cleared = Vec::new();
        ring_fills(&state.view(Theme::Light, Scale::Desktop), &mut cleared);
        assert_eq!(before, cleared);
    }
}
