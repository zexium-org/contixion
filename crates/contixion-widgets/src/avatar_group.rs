//! `AvatarGroup` ウィジェット (SDD `avatar-group` 準拠)。アバターの並びと任意のラベル。
//!
//! 大きさ (`options.size`) は全アバターへ適用する。間隔は `base-gap-*`。キーボードの焦点は 1 つのアバターに置き、
//! 左右キー相当の `FocusNext` / `FocusPrevious` で端まで動く (折り返さない)。

use std::ops::Deref;

use accesskit::Role;
use contixion_core::{Effect, Reducer};
pub use contixion_design_data::components::{AvatarGroupOptions, AvatarGroupPart, AvatarGroupSize};

use crate::avatar::{AvatarSize, AvatarState};
use crate::common::token_length;
use crate::tokens::{Scale, Theme};
use crate::typography;
use crate::view::{self, View};

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct AvatarGroupState {
    options: AvatarGroupOptions,
    pub avatars: Vec<AvatarState>,
    focused: Option<usize>,
}

impl Deref for AvatarGroupState {
    type Target = AvatarGroupOptions;

    fn deref(&self) -> &Self::Target {
        &self.options
    }
}

impl AvatarGroupState {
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
    pub const fn with_size(mut self, size: AvatarGroupSize) -> Self {
        self.options.size = size;
        self
    }

    #[must_use]
    pub fn with_avatar(mut self, alt_text: impl Into<String>) -> Self {
        let mut avatar = AvatarState::new();
        avatar.alt_text = alt_text.into();
        self.avatars.push(avatar);
        self
    }

    #[must_use]
    pub const fn focused(&self) -> Option<usize> {
        self.focused
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::Group
    }

    const fn avatar_size(&self) -> AvatarSize {
        match self.options.size {
            AvatarGroupSize::N50 => AvatarSize::N50,
            AvatarGroupSize::N75 => AvatarSize::N75,
            AvatarGroupSize::N100 => AvatarSize::N100,
            AvatarGroupSize::N200 => AvatarSize::N200,
            AvatarGroupSize::N300 => AvatarSize::N300,
            AvatarGroupSize::N400 => AvatarSize::N400,
            AvatarGroupSize::N500 => AvatarSize::N500,
        }
    }

    /// アバター同士の間隔 (`base-gap-*`)。
    fn gap(&self, scale: Scale) -> f32 {
        let (name, fallback) = match self.options.size {
            AvatarGroupSize::N50 => ("base-gap-extra-small", 4.0),
            AvatarGroupSize::N75 => ("base-gap-small", 4.0),
            AvatarGroupSize::N100 => ("base-gap-medium", 6.0),
            AvatarGroupSize::N200 => ("base-gap-large", 6.0),
            AvatarGroupSize::N300 => ("base-gap-extra-large", 6.0),
            AvatarGroupSize::N400 => ("base-gap-2x-large", 8.0),
            AvatarGroupSize::N500 => ("base-gap-3x-large", 8.0),
        };
        token_length(name, scale, fallback)
    }

    /// ラベルの `font-size-*` の添字。
    const fn label_font_index(&self) -> u16 {
        match self.options.size {
            AvatarGroupSize::N50 => 50,
            AvatarGroupSize::N75 => 75,
            AvatarGroupSize::N100 => 100,
            AvatarGroupSize::N200 => 200,
            AvatarGroupSize::N300 => 300,
            AvatarGroupSize::N400 => 400,
            AvatarGroupSize::N500 => 500,
        }
    }

    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let stroke = view::token_color("background-layer-2-color", theme, scale);
        let ring = view::token_color("focus-indicator-color", theme, scale);
        let ring_width = token_length("border-width-200", scale, 2.0);
        let avatars = self.avatars.iter().enumerate().map(|(index, avatar)| {
            let mut avatar = avatar.clone();
            avatar.options.size = self.avatar_size();
            let edge = if self.focused == Some(index) {
                ring
            } else {
                stroke
            };
            avatar.view(theme, scale).border(ring_width, edge)
        });
        let label = self.options.label.as_ref().map(|label| {
            View::text(
                label.as_str(),
                typography::font_size(self.label_font_index(), scale),
                400.0,
                view::content_color(theme, scale, false),
            )
            .target(AvatarGroupPart::Label as u32)
        });
        View::row()
            .target(AvatarGroupPart::Container as u32)
            .gap(token_length("spacing-100", scale, 8.0))
            .align_center()
            .with(
                View::row()
                    .target(AvatarGroupPart::Avatars as u32)
                    .gap(self.gap(scale))
                    .with_all(avatars),
            )
            .with_all(label)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AvatarGroupAction {
    Push(AvatarState),
    /// 範囲外は無視する。
    Remove(usize),
    /// 範囲外は `None` にする。
    SetFocused(Option<usize>),
    FocusNext,
    FocusPrevious,
}

#[derive(Debug, Default, Clone, Copy)]
pub struct AvatarGroup;

impl Reducer for AvatarGroup {
    type State = AvatarGroupState;
    type Action = AvatarGroupAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            AvatarGroupAction::Push(avatar) => state.avatars.push(avatar),
            AvatarGroupAction::Remove(index) if index < state.avatars.len() => {
                state.avatars.remove(index);
                let len = state.avatars.len();
                state.focused = state.focused.filter(|&at| at < len);
            }
            AvatarGroupAction::Remove(_) => {}
            AvatarGroupAction::SetFocused(index) => {
                state.focused = index.filter(|&at| at < state.avatars.len());
            }
            AvatarGroupAction::FocusNext => {
                state.focused = state
                    .avatars
                    .len()
                    .checked_sub(1)
                    .map(|last| state.focused.map_or(0, |at| (at + 1).min(last)));
            }
            AvatarGroupAction::FocusPrevious => {
                state.focused = state
                    .avatars
                    .len()
                    .checked_sub(1)
                    .map(|last| state.focused.map_or(last, |at| at.saturating_sub(1)));
            }
        }
        Effect::none()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn group() -> AvatarGroupState {
        AvatarGroupState::new()
            .with_avatar("a")
            .with_avatar("b")
            .with_avatar("c")
    }

    #[test]
    fn focus_stops_at_both_ends() {
        let mut state = group();
        AvatarGroup.reduce(&mut state, AvatarGroupAction::FocusPrevious);
        assert_eq!(state.focused(), Some(2));
        AvatarGroup.reduce(&mut state, AvatarGroupAction::FocusNext);
        assert_eq!(state.focused(), Some(2));
        AvatarGroup.reduce(&mut state, AvatarGroupAction::SetFocused(Some(0)));
        AvatarGroup.reduce(&mut state, AvatarGroupAction::FocusPrevious);
        assert_eq!(state.focused(), Some(0));
    }

    #[test]
    fn remove_keeps_focus_in_range() {
        let mut state = group();
        AvatarGroup.reduce(&mut state, AvatarGroupAction::SetFocused(Some(2)));
        AvatarGroup.reduce(&mut state, AvatarGroupAction::Remove(2));
        assert_eq!((state.avatars.len(), state.focused()), (2, None));
        AvatarGroup.reduce(&mut state, AvatarGroupAction::Remove(9));
        assert_eq!(state.avatars.len(), 2);
    }

    #[test]
    fn out_of_range_focus_clears() {
        let mut state = group();
        AvatarGroup.reduce(&mut state, AvatarGroupAction::SetFocused(Some(3)));
        assert_eq!(state.focused(), None);
    }

    #[test]
    fn label_adds_one_node() {
        let plain = group();
        let labelled = plain.clone().with_label("3");
        let count =
            |state: &AvatarGroupState| state.view(Theme::Light, Scale::Desktop).node_count();
        assert_eq!(count(&labelled), count(&plain) + 1);
    }

    #[test]
    fn larger_size_widens_gap() {
        let small = AvatarGroupState::new().with_size(AvatarGroupSize::N50);
        let large = AvatarGroupState::new().with_size(AvatarGroupSize::N500);
        assert!(large.gap(Scale::Desktop) > small.gap(Scale::Desktop));
    }
}
