//! `BottomNavigationAndroidState` (SDD `bottom-navigation-android` 準拠)。
//!
//! 等幅の項目を横に並べる。項目はアイコンの指示子 (選択でアクセント色の薄い地) とラベル。
//! SDD の option は、棒の `labelPosition`・`background` と、項目の `label`・`icon`・`hasBadge`・`isDisabled`。
//!
//! SDD の宣言は option のみで、寸法・色・anatomy を持たない (archive-only)。
//! 寸法の定数と `secondary` の地の色は SDD に根拠がない。
//! キーボード操作は SDD の `navigate-items` (`FocusNext`・`FocusPrevious`) と `activate` (`Activate`)。
//! 無効な項目は、フォーカスの移動と選択の対象にならない。

use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_icons::IconName;

use crate::tokens::{Scale, Theme};
use crate::view::{self, View};

const BAR_HEIGHT: f32 = 80.0;
const INDICATOR_SIZE: [f32; 2] = [64.0, 32.0];
const ICON_SIZE: f32 = 24.0;
const LABEL_SIZE: f32 = 12.0;
const ITEM_GAP: f32 = 4.0;
const SELECTED_ALPHA: f32 = 0.2;
const BADGE_SIZE: f32 = 8.0;
const SIDE_PADDING: f32 = 16.0;

/// SDD の option `labelPosition`。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BottomNavigationLabelPosition {
    #[default]
    Bottom,
    Side,
}

/// SDD の option `background`。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BottomNavigationBackground {
    #[default]
    Primary,
    Secondary,
}

impl BottomNavigationBackground {
    fn fill(self, theme: Theme, scale: Scale) -> [f32; 4] {
        match self {
            Self::Primary => view::gray(50, theme, scale),
            Self::Secondary => view::gray(100, theme, scale),
        }
    }
}

/// 棒全体の option。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct BottomNavigationAndroidOptions {
    pub label_position: BottomNavigationLabelPosition,
    pub background: BottomNavigationBackground,
}

/// 項目の option (`label`・`icon`・`hasBadge`・`isDisabled`)。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BottomNavigationAndroidItem {
    icon: IconName,
    label: String,
    has_badge: bool,
    is_disabled: bool,
}

impl BottomNavigationAndroidItem {
    #[must_use]
    pub fn new(icon: IconName, label: impl Into<String>) -> Self {
        Self {
            icon,
            label: label.into(),
            has_badge: false,
            is_disabled: false,
        }
    }

    #[must_use]
    pub const fn with_badge(mut self, has_badge: bool) -> Self {
        self.has_badge = has_badge;
        self
    }

    #[must_use]
    pub const fn with_disabled(mut self, is_disabled: bool) -> Self {
        self.is_disabled = is_disabled;
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct BottomNavigationAndroidState {
    pub options: BottomNavigationAndroidOptions,
    items: Vec<BottomNavigationAndroidItem>,
    selected: usize,
    focused: Option<usize>,
}

impl BottomNavigationAndroidState {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub const fn with_options(mut self, options: BottomNavigationAndroidOptions) -> Self {
        self.options = options;
        self
    }

    #[must_use]
    pub fn with_item(mut self, item: BottomNavigationAndroidItem) -> Self {
        self.items.push(item);
        self
    }

    #[must_use]
    pub fn with_destination(self, icon: IconName, label: impl Into<String>) -> Self {
        self.with_item(BottomNavigationAndroidItem::new(icon, label))
    }

    fn is_enabled(&self, index: usize) -> bool {
        self.items.get(index).is_some_and(|item| !item.is_disabled)
    }

    /// 範囲外の添字と無効な項目は無視する。
    pub fn select(&mut self, index: usize) {
        if self.is_enabled(index) {
            self.selected = index;
        }
    }

    #[must_use]
    pub const fn selected(&self) -> usize {
        self.selected
    }

    /// キーボードフォーカスのある項目。
    #[must_use]
    pub const fn focused(&self) -> Option<usize> {
        self.focused
    }

    /// 有効な次 (`forward`) または前の項目へフォーカスを移す。端で折り返す。
    fn move_focus(&mut self, forward: bool) {
        let count = self.items.len();
        let start = self.focused.unwrap_or(self.selected);
        let next = (1..=count)
            .map(|step| {
                if forward {
                    (start + step) % count
                } else {
                    (start + count - step) % count
                }
            })
            .find(|&index| self.is_enabled(index));
        self.focused = next.or(self.focused);
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::TabList
    }

    fn item_view(
        &self,
        index: usize,
        item: &BottomNavigationAndroidItem,
        theme: Theme,
        scale: Scale,
    ) -> View {
        let selected = index == self.selected && !item.is_disabled;
        let ink = view::content_color(theme, scale, item.is_disabled);
        let accent = view::accent_color(theme, scale);
        let tint = [accent[0], accent[1], accent[2], SELECTED_ALPHA];

        let glyph = View::icon(item.icon, ICON_SIZE, if selected { accent } else { ink });
        let glyph = if item.has_badge {
            let badge = view::disc(
                BADGE_SIZE,
                view::token_color("negative-background-color-default", theme, scale),
            )
            .at(ICON_SIZE - BADGE_SIZE, 0.0);
            View::boxed()
                .size(ICON_SIZE, ICON_SIZE)
                .with(glyph)
                .with(badge)
        } else {
            glyph
        };
        let label = View::text(
            item.label.as_str(),
            LABEL_SIZE,
            if selected { 700.0 } else { 400.0 },
            ink,
        );

        let side = self.options.label_position == BottomNavigationLabelPosition::Side;
        let indicator = if side {
            View::row()
                .height(INDICATOR_SIZE[1])
                .pad_x(SIDE_PADDING)
                .gap(ITEM_GAP)
                .with(glyph)
                .with(label.clone())
        } else {
            View::row()
                .size(INDICATOR_SIZE[0], INDICATOR_SIZE[1])
                .with(glyph)
        }
        .radius(INDICATOR_SIZE[1] / 2.0)
        .align_center()
        .justify_center();
        let indicator = if selected {
            indicator.fill(tint)
        } else {
            indicator
        };
        let indicator = if self.focused == Some(index) {
            indicator.border(
                view::RING_WIDTH,
                view::token_color("focus-indicator-color", theme, scale),
            )
        } else {
            indicator
        };

        let column = View::column()
            .grow(1.0)
            .gap(ITEM_GAP)
            .align_center()
            .justify_center()
            .target(u32::try_from(index).unwrap_or(u32::MAX))
            .with(indicator);
        if side { column } else { column.with(label) }
    }

    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        View::row()
            .height(BAR_HEIGHT)
            .fill(self.options.background.fill(theme, scale))
            .with_all(
                self.items
                    .iter()
                    .enumerate()
                    .map(|(index, item)| self.item_view(index, item, theme, scale)),
            )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BottomNavigationAndroidAction {
    /// `View::target` の添字の項目を選ぶ。
    Select(usize),
    /// キーの `navigate-items`。
    FocusNext,
    FocusPrevious,
    /// キーの `activate`。フォーカスのある項目を選ぶ。
    Activate,
    /// フォーカスの出入り。`None` で外れる。
    SetFocused(Option<usize>),
}

#[derive(Debug, Default, Clone, Copy)]
pub struct BottomNavigationAndroid;

impl Reducer for BottomNavigationAndroid {
    type State = BottomNavigationAndroidState;
    type Action = BottomNavigationAndroidAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            BottomNavigationAndroidAction::Select(index) => state.select(index),
            BottomNavigationAndroidAction::FocusNext => state.move_focus(true),
            BottomNavigationAndroidAction::FocusPrevious => state.move_focus(false),
            BottomNavigationAndroidAction::Activate => {
                if let Some(index) = state.focused {
                    state.select(index);
                }
            }
            BottomNavigationAndroidAction::SetFocused(index) => {
                state.focused = index.filter(|&index| state.is_enabled(index));
            }
        }
        Effect::none()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use BottomNavigationAndroidAction as Action;

    fn bar() -> BottomNavigationAndroidState {
        BottomNavigationAndroidState::new()
            .with_destination(IconName::Folder, "Home")
            .with_item(
                BottomNavigationAndroidItem::new(IconName::Search, "Search").with_disabled(true),
            )
            .with_destination(IconName::Settings, "Settings")
    }

    fn reduced(state: &mut BottomNavigationAndroidState, action: Action) {
        let _ = BottomNavigationAndroid.reduce(state, action);
    }

    fn with_position(
        label_position: BottomNavigationLabelPosition,
    ) -> BottomNavigationAndroidState {
        bar().with_options(BottomNavigationAndroidOptions {
            label_position,
            ..BottomNavigationAndroidOptions::default()
        })
    }

    #[test]
    fn select_ignores_out_of_range_and_disabled() {
        let mut state = bar();
        reduced(&mut state, Action::Select(1));
        assert_eq!(state.selected(), 0);
        reduced(&mut state, Action::Select(9));
        assert_eq!(state.selected(), 0);
        reduced(&mut state, Action::Select(2));
        assert_eq!(state.selected(), 2);
    }

    #[test]
    fn focus_skips_disabled_items_and_wraps() {
        let mut state = bar();
        reduced(&mut state, Action::FocusNext);
        assert_eq!(state.focused(), Some(2));
        reduced(&mut state, Action::FocusNext);
        assert_eq!(state.focused(), Some(0));
        reduced(&mut state, Action::FocusPrevious);
        assert_eq!(state.focused(), Some(2));
    }

    #[test]
    fn focus_on_an_empty_bar_stays_unset() {
        let mut state = BottomNavigationAndroidState::new();
        reduced(&mut state, Action::FocusNext);
        reduced(&mut state, Action::FocusPrevious);
        assert_eq!(state.focused(), None);
    }

    #[test]
    fn activate_selects_the_focused_item() {
        let mut state = bar();
        reduced(&mut state, Action::SetFocused(Some(2)));
        reduced(&mut state, Action::Activate);
        assert_eq!(state.selected(), 2);
    }

    #[test]
    fn disabled_items_cannot_take_focus() {
        let mut state = bar();
        reduced(&mut state, Action::SetFocused(Some(1)));
        assert_eq!(state.focused(), None);
    }

    #[test]
    fn side_label_moves_into_the_indicator() {
        let item_children = |state: &BottomNavigationAndroidState| {
            let view = state.view(Theme::Light, Scale::Desktop);
            let item = &view.children[0];
            (item.children.len(), item.children[0].children.len())
        };
        assert_eq!(
            item_children(&with_position(BottomNavigationLabelPosition::Bottom)),
            (2, 1)
        );
        assert_eq!(
            item_children(&with_position(BottomNavigationLabelPosition::Side)),
            (1, 2)
        );
    }

    #[test]
    fn background_selects_the_bar_fill() {
        let fill = |background| {
            bar()
                .with_options(BottomNavigationAndroidOptions {
                    background,
                    ..BottomNavigationAndroidOptions::default()
                })
                .view(Theme::Light, Scale::Desktop)
                .paint
                .fill
        };
        assert_ne!(
            fill(BottomNavigationBackground::Primary),
            fill(BottomNavigationBackground::Secondary)
        );
    }

    #[test]
    fn badge_adds_nodes_to_the_item() {
        let nodes = |has_badge| {
            BottomNavigationAndroidState::new()
                .with_item(
                    BottomNavigationAndroidItem::new(IconName::Folder, "Home")
                        .with_badge(has_badge),
                )
                .view(Theme::Light, Scale::Desktop)
                .node_count()
        };
        assert_eq!(nodes(true), nodes(false) + 2);
    }

    #[test]
    fn focused_item_gets_a_ring() {
        let mut state = bar();
        let ring = |state: &BottomNavigationAndroidState| {
            state.view(Theme::Light, Scale::Desktop).children[0].children[0]
                .layout
                .border
        };
        assert_eq!(ring(&state), [0.0; 4]);
        reduced(&mut state, Action::SetFocused(Some(0)));
        assert_eq!(ring(&state), [view::RING_WIDTH; 4]);
    }
}
