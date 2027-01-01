//! `SegmentedControl` (SDD `segmented-control`). Arrows wrap over enabled items.
//! `automatic` selects on focus; `manual` on Space / Enter.

use std::ops::{Deref, DerefMut};

use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_design_data::components::{
    SegmentedControlAlignment, SegmentedControlKeyboardActivation, SegmentedControlOptions,
    SegmentedControlOrientation,
};
use contixion_icons::IconName;
use contixion_input::Key;

use crate::common::{Size, token_length};
use crate::tokens::{Scale, Theme};
use crate::view::{self, Interaction, View};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SegmentItem {
    pub id: String,
    pub label: Option<String>,
    pub icon: Option<IconName>,
    pub disabled: bool,
}

impl SegmentItem {
    #[must_use]
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: Some(label.into()),
            icon: None,
            disabled: false,
        }
    }

    #[must_use]
    pub const fn with_icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SegmentedControlState {
    pub options: SegmentedControlOptions,
    pub items: Vec<SegmentItem>,
    pub hovered: Option<usize>,
    pub focused: Option<usize>,
    pub active: Option<usize>,
}

impl Deref for SegmentedControlState {
    type Target = SegmentedControlOptions;

    fn deref(&self) -> &Self::Target {
        &self.options
    }
}

impl DerefMut for SegmentedControlState {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.options
    }
}

impl SegmentedControlState {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn with_item(mut self, item: SegmentItem) -> Self {
        self.items.push(item);
        self
    }

    #[must_use]
    pub fn selected(&self) -> Option<usize> {
        let id = self.options.selected_item.as_deref()?;
        self.items.iter().position(|item| item.id == id)
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::RadioGroup
    }

    const fn horizontal(&self) -> bool {
        matches!(
            self.options.orientation,
            SegmentedControlOrientation::Horizontal
        )
    }

    fn enabled(&self, index: usize) -> bool {
        !self.options.is_disabled && self.items.get(index).is_some_and(|item| !item.disabled)
    }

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

    fn select(&mut self, index: usize) {
        if self.enabled(index) {
            self.options.selected_item = self.items.get(index).map(|item| item.id.clone());
        }
    }

    fn move_focus(&mut self, forward: bool) {
        if let Some(index) = self.neighbor(self.focused, forward) {
            self.focused = Some(index);
            if matches!(
                self.options.keyboard_activation,
                SegmentedControlKeyboardActivation::Automatic
            ) {
                self.select(index);
            }
        }
    }

    fn step(&self) -> Size {
        Size::from(self.options.size)
    }

    /// `segmented-control-item-height` is the M value; other sizes scale proportionally.
    #[must_use]
    pub fn item_height(&self, scale: Scale) -> f32 {
        token_length("segmented-control-item-height", scale, 32.0)
            * self.step().pick([0.75, 1.0, 1.25, 1.5])
    }

    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let font = view::font(self.step(), scale);
        let height = self.item_height(scale);
        let border = token_length("segmented-control-selection-border-width", scale, 2.0);
        let selected = self.selected();
        let item = |index: usize, item: &SegmentItem| {
            let state = Interaction::at(index, (self.hovered, self.focused, self.active))
                .when(self.enabled(index));
            let ink = state.content_color(theme, scale, self.options.is_disabled || item.disabled);
            let current = selected == Some(index);
            let edge = if state.focused {
                state.ring_color(theme, scale)
            } else if current && !self.options.hide_tracker {
                view::gray(800, theme, scale)
            } else {
                view::CLEAR
            };
            let cell = View::row()
                .min_height(height)
                .pad_x(12.0 - border)
                .gap(6.0)
                .align_center()
                .justify_center()
                .border(border, edge)
                .radius(6.0)
                .fill(if current && !self.options.hide_tracker {
                    view::token_color("gray-50", theme, scale)
                } else {
                    view::CLEAR
                })
                .with_all(item.icon.map(|icon| View::icon(icon, font * 1.2, ink)))
                .with_all(item.label.as_deref().map(|label| {
                    View::text(label, font, if current { 700.0 } else { 400.0 }, ink)
                }));
            if self.options.is_fluid {
                cell.grow(1.0)
            } else {
                cell
            }
        };
        let track = if self.horizontal() {
            View::row()
        } else {
            View::column()
        };
        let track = match self.options.alignment {
            SegmentedControlAlignment::Start => track,
            SegmentedControlAlignment::Center => track.justify_center(),
        };
        track
            .pad_all(2.0)
            .gap(2.0)
            .radius(8.0)
            .fill(view::gray(200, theme, scale))
            .with_all(self.items.iter().enumerate().map(|(i, it)| item(i, it)))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SegmentedControlAction {
    Select(usize),
    SetHovered(Option<usize>),
    SetActive(Option<usize>),
    SetFocused(Option<usize>),
    Key(Key),
    SetDisabled(bool),
}

#[derive(Debug, Default, Clone, Copy)]
pub struct SegmentedControl;

impl Reducer for SegmentedControl {
    type State = SegmentedControlState;
    type Action = SegmentedControlAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        let len = state.items.len();
        let within = |index: Option<usize>| index.filter(|&i| i < len);
        match action {
            SegmentedControlAction::SetDisabled(disabled) => {
                state.options.is_disabled = disabled;
                if disabled {
                    (state.hovered, state.active) = (None, None);
                }
            }
            _ if state.options.is_disabled => {}
            SegmentedControlAction::Select(index) => state.select(index),
            SegmentedControlAction::SetHovered(index) => state.hovered = within(index),
            SegmentedControlAction::SetActive(index) => state.active = within(index),
            SegmentedControlAction::SetFocused(index) => state.focused = within(index),
            SegmentedControlAction::Key(key) => {
                let horizontal = state.horizontal();
                match key {
                    Key::ArrowRight if horizontal => state.move_focus(true),
                    Key::ArrowLeft if horizontal => state.move_focus(false),
                    Key::ArrowDown if !horizontal => state.move_focus(true),
                    Key::ArrowUp if !horizontal => state.move_focus(false),
                    Key::Enter | Key::Character(' ') => {
                        if let Some(index) = state.focused {
                            state.select(index);
                        }
                    }
                    _ => {}
                }
            }
        }
        Effect::none()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state() -> SegmentedControlState {
        SegmentedControlState::new()
            .with_item(SegmentItem::new("a", "A"))
            .with_item(SegmentItem::new("b", "B").with_disabled(true))
            .with_item(SegmentItem::new("c", "C"))
    }

    fn key(state: &mut SegmentedControlState, key: Key) {
        SegmentedControl.reduce(state, SegmentedControlAction::Key(key));
    }

    #[test]
    fn select_stores_item_id_and_skips_disabled() {
        let mut state = state();
        SegmentedControl.reduce(&mut state, SegmentedControlAction::Select(2));
        assert_eq!(state.selected(), Some(2));
        SegmentedControl.reduce(&mut state, SegmentedControlAction::Select(1));
        assert_eq!(state.selected(), Some(2));
        SegmentedControl.reduce(&mut state, SegmentedControlAction::Select(9));
        assert_eq!(state.selected(), Some(2));
    }

    #[test]
    fn manual_arrows_move_focus_without_selecting() {
        let mut state = state();
        SegmentedControl.reduce(&mut state, SegmentedControlAction::SetFocused(Some(0)));
        key(&mut state, Key::ArrowRight);
        assert_eq!((state.focused, state.selected()), (Some(2), None));
        key(&mut state, Key::ArrowRight);
        assert_eq!(state.focused, Some(0));
        key(&mut state, Key::Character(' '));
        assert_eq!(state.selected(), Some(0));
    }

    #[test]
    fn automatic_arrows_select() {
        let mut state = state();
        state.options.keyboard_activation = SegmentedControlKeyboardActivation::Automatic;
        SegmentedControl.reduce(&mut state, SegmentedControlAction::SetFocused(Some(0)));
        key(&mut state, Key::ArrowLeft);
        assert_eq!(state.selected(), Some(2));
    }

    #[test]
    fn arrows_follow_orientation() {
        let mut state = state();
        SegmentedControl.reduce(&mut state, SegmentedControlAction::SetFocused(Some(0)));
        key(&mut state, Key::ArrowDown);
        assert_eq!(state.focused, Some(0));
        state.options.orientation = SegmentedControlOrientation::Vertical;
        key(&mut state, Key::ArrowDown);
        assert_eq!(state.focused, Some(2));
    }

    #[test]
    fn disabled_ignores_everything_but_enable() {
        let mut state = state();
        SegmentedControl.reduce(&mut state, SegmentedControlAction::SetDisabled(true));
        SegmentedControl.reduce(&mut state, SegmentedControlAction::Select(0));
        SegmentedControl.reduce(&mut state, SegmentedControlAction::SetHovered(Some(0)));
        assert_eq!((state.selected(), state.hovered), (None, None));
    }

    #[test]
    fn item_without_match_means_no_selection() {
        let mut state = state();
        state.options.selected_item = Some("zzz".to_owned());
        assert_eq!(state.selected(), None);
    }
}
