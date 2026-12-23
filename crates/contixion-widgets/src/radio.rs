//! Radio ウィジェット (SDD `radio-button` 準拠)。
//!
//! `is_error` は選択の有無によらず輪を否定色にする (`checkbox` の `box_color` と同じ順序で、
//! 無効が優先する)。

use contixion_design_data::components::RadioButtonSize;
use std::ops::{Deref, DerefMut};

use accesskit::Role;
use contixion_core::{Effect, Reducer};
pub use contixion_design_data::components::RadioButtonOptions;

use crate::common::{Size, resolve_color_or, resolve_length_or};
use crate::tokens::{Scale, Theme, TokenName};
use crate::view::{self, View};

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RadioState {
    pub options: RadioButtonOptions,
    pub hovered: bool,
    pub focused: bool,
    pub active: bool,
}

impl Deref for RadioState {
    type Target = RadioButtonOptions;

    fn deref(&self) -> &Self::Target {
        &self.options
    }
}

impl DerefMut for RadioState {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.options
    }
}

impl RadioState {
    #[must_use]
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            options: RadioButtonOptions {
                label: Some(label.into()),
                ..RadioButtonOptions::default()
            },
            ..Self::default()
        }
    }

    #[must_use]
    pub fn with_options(mut self, options: RadioButtonOptions) -> Self {
        self.options = options;
        self
    }

    #[must_use]
    pub fn with_label(mut self, label: impl Into<String>) -> Self {
        self.options.label = Some(label.into());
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
    pub const fn with_error(mut self, error: bool) -> Self {
        self.options.is_error = error;
        self
    }

    #[must_use]
    pub const fn with_selected(mut self, selected: bool) -> Self {
        self.options.is_selected = selected;
        self
    }

    #[must_use]
    pub fn with_size(mut self, size: impl Into<RadioButtonSize>) -> Self {
        self.options.size = size.into();
        self
    }

    #[must_use]
    pub fn label(&self) -> &str {
        self.options.label.as_deref().unwrap_or("")
    }

    fn step(&self) -> Size {
        Size::from(self.options.size)
    }

    #[must_use]
    pub fn height(&self, scale: Scale) -> f32 {
        let step = self.step();
        let token = step.pick([
            TokenName::ComponentHeight75,
            TokenName::ComponentHeight100,
            TokenName::ComponentHeight200,
            TokenName::ComponentHeight300,
        ]);
        resolve_length_or(
            Some(token),
            Theme::Light,
            scale,
            step.pick([24.0, 32.0, 40.0, 48.0]),
        )
    }

    #[must_use]
    pub fn control_size(&self, scale: Scale) -> f32 {
        let step = self.step();
        let token = step.pick([
            TokenName::RadioButtonControlSizeSmall,
            TokenName::RadioButtonControlSizeMedium,
            TokenName::RadioButtonControlSizeLarge,
            TokenName::RadioButtonControlSizeExtraLarge,
        ]);
        resolve_length_or(
            Some(token),
            Theme::Light,
            scale,
            step.pick([12.0, 14.0, 16.0, 18.0]),
        )
    }

    #[must_use]
    pub fn content_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        if self.is_disabled {
            resolve_color_or(
                Some(TokenName::DisabledContentColor),
                theme,
                scale,
                [0.55, 0.55, 0.55, 1.0],
            )
        } else {
            resolve_color_or(
                Some(TokenName::NeutralContentColorDefault),
                theme,
                scale,
                [0.15, 0.15, 0.15, 1.0],
            )
        }
    }

    #[must_use]
    pub(crate) fn button_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        if self.is_disabled {
            resolve_color_or(
                Some(TokenName::DisabledContentColor),
                theme,
                scale,
                [0.55, 0.55, 0.55, 1.0],
            )
        } else if self.is_error {
            resolve_color_or(
                Some(TokenName::NegativeColor900),
                theme,
                scale,
                [0.85, 0.15, 0.15, 1.0],
            )
        } else if self.is_selected {
            if self.is_emphasized {
                resolve_color_or(
                    Some(TokenName::AccentColor900),
                    theme,
                    scale,
                    [0.1, 0.45, 0.9, 1.0],
                )
            } else {
                resolve_color_or(
                    Some(TokenName::NeutralBackgroundColorSelectedDefault),
                    theme,
                    scale,
                    [0.2, 0.2, 0.2, 1.0],
                )
            }
        } else {
            self.content_color(theme, scale)
        }
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::RadioButton
    }

    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let side = self.control_size(scale);
        let thickness = if self.is_selected { side * 0.3 } else { 2.0 };
        View::row()
            .min_height(self.height(scale))
            .gap(8.0)
            .align_center()
            .with(view::ring(side, thickness, self.button_color(theme, scale)))
            .with(View::text(
                self.label(),
                view::font(self.step(), scale),
                400.0,
                self.content_color(theme, scale),
            ))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RadioAction {
    Select,
    SetHovered(bool),
    SetFocused(bool),
    SetActive(bool),
    SetError(bool),
    SetDisabled(bool),
}

#[derive(Debug, Default, Clone, Copy)]
pub struct Radio;

contixion_widgets_core::impl_interactive!(RadioState, Radio, RadioAction {
    set_hovered => SetHovered,
    set_active => SetActive,
    set_focused => SetFocused,
});

impl Reducer for Radio {
    type State = RadioState;
    type Action = RadioAction;

    /// `is_disabled` は `SetDisabled` 以外のすべての操作を止める。
    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            RadioAction::SetDisabled(disabled) => state.options.is_disabled = disabled,
            _ if state.options.is_disabled => {}
            RadioAction::Select => state.options.is_selected = true,
            RadioAction::SetError(error) => state.options.is_error = error,
            RadioAction::SetHovered(hovered) => state.hovered = hovered,
            RadioAction::SetFocused(focused) => state.focused = focused,
            RadioAction::SetActive(active) => state.active = active,
        }
        Effect::none()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn negative() -> [f32; 4] {
        resolve_color_or(
            Some(TokenName::NegativeColor900),
            Theme::Light,
            Scale::Desktop,
            [0.85, 0.15, 0.15, 1.0],
        )
    }

    #[test]
    fn error_colors_ring_negative_selected_or_not() {
        let mut state = RadioState::new("A");
        assert_ne!(state.button_color(Theme::Light, Scale::Desktop), negative());
        Radio.reduce(&mut state, RadioAction::SetError(true));
        assert!(state.options.is_error);
        assert_eq!(state.button_color(Theme::Light, Scale::Desktop), negative());
        Radio.reduce(&mut state, RadioAction::Select);
        assert_eq!(state.button_color(Theme::Light, Scale::Desktop), negative());
        Radio.reduce(&mut state, RadioAction::SetError(false));
        assert_ne!(state.button_color(Theme::Light, Scale::Desktop), negative());
    }

    #[test]
    fn disabled_wins_over_error() {
        let mut state = RadioState::new("A");
        Radio.reduce(&mut state, RadioAction::SetError(true));
        Radio.reduce(&mut state, RadioAction::SetDisabled(true));
        assert_ne!(state.button_color(Theme::Light, Scale::Desktop), negative());
    }
}
