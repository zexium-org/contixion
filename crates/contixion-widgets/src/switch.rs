//! Switch ウィジェット (SDD 準拠)。

use contixion_design_data::components::SwitchSize;
use std::ops::{Deref, DerefMut};

use accesskit::Role;
use contixion_core::{Effect, Reducer};
pub use contixion_design_data::components::SwitchOptions;

use crate::common::{Size, resolve_color_or, resolve_length_or};
use crate::tokens::{Scale, Theme, TokenName};
use crate::view::{self, View};

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SwitchState {
    pub options: SwitchOptions,
    pub hovered: bool,
    pub focused: bool,
    pub active: bool,
}

impl Deref for SwitchState {
    type Target = SwitchOptions;

    fn deref(&self) -> &Self::Target {
        &self.options
    }
}

impl DerefMut for SwitchState {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.options
    }
}

impl SwitchState {
    #[must_use]
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            options: SwitchOptions {
                label: Some(label.into()),
                ..SwitchOptions::default()
            },
            ..Self::default()
        }
    }

    #[must_use]
    pub fn with_options(mut self, options: SwitchOptions) -> Self {
        self.options = options;
        self
    }

    #[must_use]
    pub fn with_label(mut self, label: impl Into<String>) -> Self {
        self.options.label = Some(label.into());
        self
    }

    #[must_use]
    pub const fn with_hidden_label(mut self, hidden: bool) -> Self {
        self.options.hide_label = hidden;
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
    pub const fn with_read_only(mut self, read_only: bool) -> Self {
        self.options.is_read_only = read_only;
        self
    }

    #[must_use]
    pub const fn with_selected(mut self, selected: bool) -> Self {
        self.options.is_selected = selected;
        self
    }

    #[must_use]
    pub fn with_size(mut self, size: impl Into<SwitchSize>) -> Self {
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
    pub fn min_height(&self, scale: Scale) -> f32 {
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
    pub fn control_width(&self, scale: Scale) -> f32 {
        let step = self.step();
        let token = step.pick([
            TokenName::SwitchControlWidthSmall,
            TokenName::SwitchControlWidthMedium,
            TokenName::SwitchControlWidthLarge,
            TokenName::SwitchControlWidthExtraLarge,
        ]);
        resolve_length_or(
            Some(token),
            Theme::Light,
            scale,
            step.pick([22.0, 26.0, 30.0, 34.0]),
        )
    }

    #[must_use]
    pub fn control_height(&self, scale: Scale) -> f32 {
        let step = self.step();
        let token = step.pick([
            TokenName::SwitchControlHeightSmall,
            TokenName::SwitchControlHeightMedium,
            TokenName::SwitchControlHeightLarge,
            TokenName::SwitchControlHeightExtraLarge,
        ]);
        resolve_length_or(
            Some(token),
            Theme::Light,
            scale,
            step.pick([14.0, 16.0, 18.0, 20.0]),
        )
    }

    #[must_use]
    pub(crate) fn label_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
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
    pub(crate) fn track_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        if self.is_disabled {
            resolve_color_or(
                Some(TokenName::DisabledContentColor),
                theme,
                scale,
                [0.55, 0.55, 0.55, 1.0],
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
            self.label_color(theme, scale)
        }
    }

    /// 選択状態のつまみの色。強調の塗りは白、中立の塗りは反転色。
    #[must_use]
    pub(crate) fn thumb_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        if self.is_emphasized && !self.is_disabled {
            view::white(theme, scale)
        } else {
            view::inverse_color(theme, scale)
        }
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::Switch
    }

    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let (w, h) = (self.control_width(scale), self.control_height(scale));
        let thumb = h - 4.0;
        let edge = (h - thumb) / 2.0;
        let off = if self.is_disabled {
            view::gray(300, theme, scale)
        } else {
            view::gray(800, theme, scale)
        };
        let track = View::row().size(w, h).radius(h / 2.0).align_center();
        let track = if self.is_selected {
            track
                .fill(self.track_color(theme, scale))
                .pad_x(edge)
                .justify_end()
                .with(view::disc(thumb, self.thumb_color(theme, scale)))
        } else {
            track
                .border(2.0, off)
                .pad_x(edge - 2.0)
                .with(view::disc(thumb, off))
        };
        let row = View::row()
            .min_height(self.min_height(scale))
            .gap(8.0)
            .align_center()
            .with(track);
        if self.hide_label {
            row
        } else {
            row.with(View::text(
                self.label(),
                view::font(self.step(), scale),
                400.0,
                self.label_color(theme, scale),
            ))
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SwitchAction {
    Toggle,
    SetSelected(bool),
    SetHovered(bool),
    SetFocused(bool),
    SetActive(bool),
    SetDisabled(bool),
}

#[derive(Debug, Default, Clone, Copy)]
pub struct Switch;

contixion_widgets_core::impl_interactive!(SwitchState, Switch, SwitchAction {
    set_hovered => SetHovered,
    set_active => SetActive,
    set_focused => SetFocused,
});

impl Reducer for Switch {
    type State = SwitchState;
    type Action = SwitchAction;

    /// `is_disabled` はすべての操作を止める。`is_read_only` は `Toggle` (activate) だけを止め、
    /// focus・hover・press の表示は通す (SDD 4.6 toggle 契約)。
    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            SwitchAction::SetDisabled(disabled) => state.options.is_disabled = disabled,
            _ if state.options.is_disabled => {}
            SwitchAction::SetFocused(focused) => state.focused = focused,
            SwitchAction::Toggle if state.options.is_read_only => {}
            SwitchAction::Toggle => state.options.is_selected = !state.options.is_selected,
            SwitchAction::SetSelected(selected) => state.options.is_selected = selected,
            SwitchAction::SetHovered(hovered) => state.hovered = hovered,
            SwitchAction::SetActive(active) => state.active = active,
        }
        Effect::none()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read_only_state() -> SwitchState {
        let mut state = SwitchState::new("Wi-Fi");
        state.options.is_read_only = true;
        state
    }

    #[test]
    fn read_only_ignores_toggle() {
        let mut state = read_only_state();
        Switch.reduce(&mut state, SwitchAction::Toggle);
        assert!(!state.options.is_selected);
    }

    #[test]
    fn read_only_keeps_focus_hover_press() {
        let mut state = read_only_state();
        Switch.reduce(&mut state, SwitchAction::SetFocused(true));
        Switch.reduce(&mut state, SwitchAction::SetHovered(true));
        Switch.reduce(&mut state, SwitchAction::SetActive(true));
        assert!(state.focused && state.hovered && state.active);
    }
}
