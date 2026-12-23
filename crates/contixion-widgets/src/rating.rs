//! `Rating` ウィジェット (SDD `rating` 準拠)。星の数で 0..=`MAX` の整数値を選ぶ。
//!
//! 値は `options.value` が唯一の保持先。`SetValue` は `0..=MAX` の整数へ丸める。ホバー中の星 (`preview`) は、
//! 値の代わりにその星までを塗って描く。無効のとき `SetDisabled` 以外は無視する。

use std::ops::{Deref, DerefMut};

use accesskit::Role;
use contixion_core::{Effect, Reducer};
pub use contixion_design_data::components::RatingOptions;
use contixion_design_data::components::RatingSize;
use contixion_icons::IconName;

use crate::common::token_length;
use crate::num::{f32_usize, f64_f32, usize_f32};
use crate::tokens::{Scale, Theme};
use crate::view::{self, View};

/// 星の数。
pub const MAX: usize = 5;

#[derive(Debug, Clone, PartialEq, Default)]
pub struct RatingState {
    pub options: RatingOptions,
    /// ホバー中の星の添字。
    pub preview: Option<usize>,
    pub focused: bool,
    pub active: bool,
}

impl Deref for RatingState {
    type Target = RatingOptions;

    fn deref(&self) -> &Self::Target {
        &self.options
    }
}

impl DerefMut for RatingState {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.options
    }
}

fn clamp_stars(value: f64) -> f64 {
    value.round().clamp(0.0, f64::from(usize_f32(MAX)))
}

impl RatingState {
    #[must_use]
    pub fn new(value: f64) -> Self {
        let mut state = Self::default();
        state.options.value = clamp_stars(value);
        state
    }

    #[must_use]
    pub fn with_options(mut self, options: RatingOptions) -> Self {
        self.options = options;
        self
    }

    #[must_use]
    pub fn with_value(mut self, value: f64) -> Self {
        self.options.value = clamp_stars(value);
        self
    }

    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.options.is_disabled = disabled;
        self
    }

    #[must_use]
    pub const fn with_emphasized(mut self, emphasized: bool) -> Self {
        self.options.is_emphasized = emphasized;
        self
    }

    #[must_use]
    pub fn with_size(mut self, size: impl Into<RatingSize>) -> Self {
        self.options.size = size.into();
        self
    }

    /// 選択済みの星の数。
    #[must_use]
    pub fn stars(&self) -> usize {
        f32_usize(f64_f32(clamp_stars(self.options.value)))
    }

    /// 塗る星の数。ホバー中はその星まで。
    #[must_use]
    pub fn shown(&self) -> usize {
        self.preview
            .map_or_else(|| self.stars(), |index| (index + 1).min(MAX))
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::Slider
    }

    const fn compact(&self) -> bool {
        matches!(self.options.size, RatingSize::S)
    }

    /// 全体の高さ。
    #[must_use]
    pub fn height(&self, scale: Scale) -> f32 {
        if self.compact() {
            token_length("rating-height-small", scale, 24.0)
        } else {
            token_length("rating-height-medium", scale, 32.0)
        }
    }

    /// 星 1 つの一辺。
    #[must_use]
    pub fn star_size(&self, scale: Scale) -> f32 {
        self.height(scale) * 0.625
    }

    #[must_use]
    pub fn star_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        if self.options.is_disabled {
            view::content_color(theme, scale, true)
        } else if self.options.is_emphasized {
            view::accent_color(theme, scale)
        } else {
            view::content_color(theme, scale, false)
        }
    }

    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let side = self.star_size(scale);
        let color = self.star_color(theme, scale);
        let shown = self.shown();
        let focus = if self.focused && !self.options.is_disabled {
            view::token_color("focus-indicator-color", theme, scale)
        } else {
            view::CLEAR
        };
        View::row()
            .min_height(self.height(scale))
            .gap(side * 0.25)
            .align_center()
            .pad_x(4.0)
            .border(2.0, focus)
            .radius(4.0)
            .with_all((0..MAX).map(|index| {
                let name = if index < shown {
                    IconName::StarFilled
                } else {
                    IconName::Star
                };
                View::icon(name, side, color)
            }))
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum RatingAction {
    /// `0..=MAX` の整数へ丸める。
    SetValue(f64),
    /// 添字 `index` の星を選ぶ (値は `index + 1`)。範囲外は無視する。
    Select(usize),
    Increment,
    Decrement,
    /// 範囲外は `None` にする。
    Preview(Option<usize>),
    SetFocused(bool),
    SetActive(bool),
    SetDisabled(bool),
}

#[derive(Debug, Default, Clone, Copy)]
pub struct Rating;

contixion_widgets_core::impl_interactive!(RatingState, Rating, RatingAction {
    set_active => SetActive,
    set_focused => SetFocused,
});

impl Reducer for Rating {
    type State = RatingState;
    type Action = RatingAction;

    /// `is_disabled` は `SetDisabled` 以外のすべての操作を止める。
    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            RatingAction::SetDisabled(disabled) => {
                state.options.is_disabled = disabled;
                if disabled {
                    state.preview = None;
                    state.active = false;
                }
            }
            _ if state.options.is_disabled => {}
            RatingAction::SetValue(value) => state.options.value = clamp_stars(value),
            RatingAction::Select(index) if index < MAX => {
                state.options.value = f64::from(usize_f32(index + 1));
            }
            RatingAction::Select(_) => {}
            RatingAction::Increment => state.options.value = clamp_stars(state.options.value + 1.0),
            RatingAction::Decrement => state.options.value = clamp_stars(state.options.value - 1.0),
            RatingAction::Preview(index) => state.preview = index.filter(|&index| index < MAX),
            RatingAction::SetFocused(focused) => state.focused = focused,
            RatingAction::SetActive(active) => state.active = active,
        }
        Effect::none()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn select_sets_one_based_value() {
        let mut state = RatingState::default();
        Rating.reduce(&mut state, RatingAction::Select(2));
        assert_eq!(state.stars(), 3);
        Rating.reduce(&mut state, RatingAction::Select(MAX));
        assert_eq!(state.stars(), 3);
    }

    #[test]
    fn steps_clamp_at_bounds() {
        let mut state = RatingState::new(5.0);
        Rating.reduce(&mut state, RatingAction::Increment);
        assert_eq!(state.stars(), MAX);
        let mut state = RatingState::default();
        Rating.reduce(&mut state, RatingAction::Decrement);
        assert_eq!(state.stars(), 0);
    }

    #[test]
    fn set_value_rounds_and_clamps() {
        let mut state = RatingState::default();
        Rating.reduce(&mut state, RatingAction::SetValue(3.6));
        assert_eq!(state.stars(), 4);
        Rating.reduce(&mut state, RatingAction::SetValue(99.0));
        assert_eq!(state.stars(), MAX);
        Rating.reduce(&mut state, RatingAction::SetValue(-2.0));
        assert_eq!(state.stars(), 0);
    }

    #[test]
    fn preview_replaces_value_until_cleared() {
        let mut state = RatingState::new(2.0);
        Rating.reduce(&mut state, RatingAction::Preview(Some(3)));
        assert_eq!(state.shown(), 4);
        Rating.reduce(&mut state, RatingAction::Preview(None));
        assert_eq!(state.shown(), 2);
        Rating.reduce(&mut state, RatingAction::Preview(Some(MAX)));
        assert_eq!(state.preview, None);
    }

    #[test]
    fn disabled_ignores_everything_but_enable() {
        let mut state = RatingState::new(1.0);
        Rating.reduce(&mut state, RatingAction::SetDisabled(true));
        Rating.reduce(&mut state, RatingAction::Select(4));
        Rating.reduce(&mut state, RatingAction::Preview(Some(2)));
        assert_eq!((state.stars(), state.preview), (1, None));
    }

    #[test]
    fn draws_one_icon_per_star() {
        let view = RatingState::new(2.0).view(Theme::Light, Scale::Desktop);
        assert_eq!(view.node_count(), MAX + 1);
    }
}
