//! Checkbox ウィジェット (SDD 準拠)。

use contixion_design_data::components::CheckboxSize;
use std::ops::{Deref, DerefMut};

use accesskit::Role;
use contixion_core::{Effect, Reducer};
pub use contixion_design_data::components::CheckboxOptions;
use contixion_icons::IconName;

use crate::common::{Size, resolve_color_or, resolve_length_or};
use crate::tokens::{Scale, Theme, TokenName};
use crate::view::{self, View};

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CheckboxState {
    pub options: CheckboxOptions,
    pub hovered: bool,
    pub focused: bool,
    pub active: bool,
}

impl Deref for CheckboxState {
    type Target = CheckboxOptions;

    fn deref(&self) -> &Self::Target {
        &self.options
    }
}

impl DerefMut for CheckboxState {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.options
    }
}

impl CheckboxState {
    #[must_use]
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            options: CheckboxOptions {
                label: Some(label.into()),
                ..CheckboxOptions::default()
            },
            ..Self::default()
        }
    }

    #[must_use]
    pub fn with_options(mut self, options: CheckboxOptions) -> Self {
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
    pub const fn with_indeterminate(mut self, indeterminate: bool) -> Self {
        self.options.is_indeterminate = indeterminate;
        self
    }

    #[must_use]
    pub const fn with_read_only(mut self, read_only: bool) -> Self {
        self.options.is_read_only = read_only;
        self
    }

    #[must_use]
    pub const fn with_required(mut self, required: bool) -> Self {
        self.options.is_required = required;
        self
    }

    #[must_use]
    pub const fn with_selected(mut self, selected: bool) -> Self {
        self.options.is_selected = selected;
        self
    }

    #[must_use]
    pub fn with_size(mut self, size: impl Into<CheckboxSize>) -> Self {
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
            TokenName::CheckboxControlSizeSmall,
            TokenName::CheckboxControlSizeMedium,
            TokenName::CheckboxControlSizeLarge,
            TokenName::CheckboxControlSizeExtraLarge,
        ]);
        resolve_length_or(
            Some(token),
            Theme::Light,
            scale,
            step.pick([14.0, 16.0, 18.0, 20.0]),
        )
    }

    /// 不確定の記号 (`UiDash`) の一辺。
    #[must_use]
    pub fn dash_icon_size(&self, scale: Scale) -> f32 {
        let step = self.step();
        let token = step.pick([
            TokenName::DashIconSize75,
            TokenName::DashIconSize100,
            TokenName::DashIconSize200,
            TokenName::DashIconSize300,
        ]);
        resolve_length_or(
            Some(token),
            Theme::Light,
            scale,
            step.pick([8.0, 10.0, 12.0, 12.0]),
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
    pub(crate) fn box_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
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
        } else if self.is_selected || self.is_indeterminate {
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

    /// 選択面に重ねる記号の色。強調・エラーの塗りは白、中立の塗りは反転色。
    #[must_use]
    pub(crate) fn mark_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        if self.is_emphasized || self.is_error {
            view::white(theme, scale)
        } else {
            view::inverse_color(theme, scale)
        }
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::CheckBox
    }

    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let side = self.control_size(scale);
        let color = self.box_color(theme, scale);
        let filled = self.is_selected || self.is_indeterminate;
        let mark_color = self.mark_color(theme, scale);
        let mark = if self.is_indeterminate {
            View::icon(IconName::UiDash, self.dash_icon_size(scale), mark_color)
        } else {
            View::icon(IconName::Checkmark, side, mark_color)
        };
        let control = View::row()
            .size(side, side)
            .radius(side * 0.25)
            .align_center()
            .justify_center();
        let control = if filled {
            control.fill(color).with(mark)
        } else {
            control.border(2.0, color)
        };
        View::row()
            .min_height(self.height(scale))
            .gap(8.0)
            .align_center()
            .with(control)
            .with(View::text(
                self.label(),
                view::font(self.step(), scale),
                400.0,
                self.content_color(theme, scale),
            ))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CheckboxAction {
    Toggle,
    SetSelected(bool),
    SetIndeterminate(bool),
    SetHovered(bool),
    SetFocused(bool),
    SetActive(bool),
    SetDisabled(bool),
}

#[derive(Debug, Default, Clone, Copy)]
pub struct Checkbox;

contixion_widgets_core::impl_interactive!(CheckboxState, Checkbox, CheckboxAction {
    set_hovered => SetHovered,
    set_active => SetActive,
    set_focused => SetFocused,
});

impl Reducer for Checkbox {
    type State = CheckboxState;
    type Action = CheckboxAction;

    /// `is_disabled` は `SetDisabled` 以外のすべての操作を止める。
    /// `is_read_only` は `Toggle` (activate) だけを止め、focus・hover・press の表示は通す (SDD 4.6 toggle 契約)。
    /// `Toggle` は `is_selected` を反転し `is_indeterminate` を解く (選択かつ不確定は解除される)。
    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        let options = &mut state.options;
        match action {
            CheckboxAction::SetDisabled(disabled) => options.is_disabled = disabled,
            _ if options.is_disabled => {}
            CheckboxAction::Toggle if options.is_read_only => {}
            CheckboxAction::Toggle => {
                options.is_selected = !options.is_selected;
                options.is_indeterminate = false;
            }
            CheckboxAction::SetSelected(selected) => {
                options.is_selected = selected;
                options.is_indeterminate = false;
            }
            CheckboxAction::SetIndeterminate(indeterminate) => {
                options.is_indeterminate = indeterminate;
            }
            CheckboxAction::SetHovered(hovered) => state.hovered = hovered,
            CheckboxAction::SetFocused(focused) => state.focused = focused,
            CheckboxAction::SetActive(active) => state.active = active,
        }
        Effect::none()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state(selected: bool, indeterminate: bool, read_only: bool) -> CheckboxState {
        let mut state = CheckboxState::new("Accept");
        state.options.is_selected = selected;
        state.options.is_indeterminate = indeterminate;
        state.options.is_read_only = read_only;
        state
    }

    #[test]
    fn read_only_ignores_toggle() {
        let mut state = state(false, false, true);
        Checkbox.reduce(&mut state, CheckboxAction::Toggle);
        assert!(!state.is_selected);
    }

    #[test]
    fn read_only_keeps_focus_hover_press() {
        let mut state = state(false, false, true);
        Checkbox.reduce(&mut state, CheckboxAction::SetFocused(true));
        Checkbox.reduce(&mut state, CheckboxAction::SetHovered(true));
        Checkbox.reduce(&mut state, CheckboxAction::SetActive(true));
        assert!(state.focused && state.hovered && state.active);
    }

    #[test]
    fn toggle_unchecks_selected_and_indeterminate() {
        let mut state = state(true, true, false);
        Checkbox.reduce(&mut state, CheckboxAction::Toggle);
        assert!(!state.is_selected && !state.is_indeterminate);
    }

    #[test]
    fn toggle_checks_unselected_indeterminate() {
        let mut state = state(false, true, false);
        Checkbox.reduce(&mut state, CheckboxAction::Toggle);
        assert!(state.is_selected && !state.is_indeterminate);
    }
}
