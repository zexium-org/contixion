//! `ActionButton` ウィジェット (SDD 準拠)。

use std::ops::{Deref, DerefMut};

use crate::tokens::{Scale, Theme, TokenName, token_by_name};
use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_design_data::OptionError;
use contixion_design_data::components::{
    ActionButtonOptions, ActionButtonPart, ActionButtonSize,
    ActionButtonState as SddActionButtonState,
};
use contixion_icons::IconName;

use crate::common::{Size, resolve_color_or, resolve_length_or};
use crate::view::{self, View};

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ActionButtonState {
    pub options: ActionButtonOptions,
    pub hovered: bool,
    pub focused: bool,
    pub active: bool,
}

impl Deref for ActionButtonState {
    type Target = ActionButtonOptions;

    fn deref(&self) -> &Self::Target {
        &self.options
    }
}

impl DerefMut for ActionButtonState {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.options
    }
}

impl ActionButtonState {
    /// activate を受け付けるか。無効と pending は受け付けない (SDD 4.6 action-button 契約)。
    /// hover・focus・press の表示は pending 中も変わる。
    #[must_use]
    pub const fn accepts_activation(&self) -> bool {
        !self.options.is_disabled && !self.options.is_pending
    }

    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// 制約 (`ActionButtonOptions::validate`) に違反する組合せを拒否して option を差し替える。
    /// 外部入力から組み立てる場合はこちらを使う。
    ///
    /// # Errors
    ///
    /// 組合せが制約に違反する場合は、その説明を返す (状態は作らない)。
    pub fn try_with_options(mut self, options: ActionButtonOptions) -> Result<Self, OptionError> {
        options.validate()?;
        self.options = options;
        Ok(self)
    }

    /// option を差し替える。制約違反は debug ビルドで `view` / `reduce` が検出する。
    #[must_use]
    pub fn with_options(mut self, options: ActionButtonOptions) -> Self {
        self.options = options;
        self
    }

    #[must_use]
    pub fn with_label(mut self, label: impl Into<String>) -> Self {
        self.options.label = Some(label.into());
        self
    }

    /// アイコンは `options.icon` が唯一の保持先である。
    #[must_use]
    pub const fn with_icon(mut self, icon: IconName) -> Self {
        self.options.icon = Some(icon);
        self
    }

    /// ラベルを隠す (アイコンのみ)。アイコンが無い組合せは制約違反になる。
    #[must_use]
    pub const fn with_hide_label(mut self, hide: bool) -> Self {
        self.options.hide_label = hide;
        self
    }

    #[must_use]
    pub fn with_size(mut self, size: impl Into<ActionButtonSize>) -> Self {
        self.options.size = size.into();
        self
    }

    #[must_use]
    pub const fn with_quiet(mut self, quiet: bool) -> Self {
        self.options.is_quiet = quiet;
        self
    }

    #[must_use]
    pub const fn with_emphasized(mut self, emphasized: bool) -> Self {
        self.options.is_emphasized = emphasized;
        self
    }

    #[must_use]
    pub const fn with_selected(mut self, selected: bool) -> Self {
        self.options.is_selected = selected;
        self
    }

    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.options.is_disabled = disabled;
        self
    }

    #[must_use]
    pub fn active_states(&self) -> Vec<SddActionButtonState> {
        let mut states = Vec::new();
        if self.hovered {
            states.push(SddActionButtonState::Hover);
        }
        if self.focused {
            states.push(SddActionButtonState::KeyboardFocus);
        }
        if self.active {
            states.push(SddActionButtonState::Down);
        }
        states
    }

    #[must_use]
    pub fn height(&self, scale: Scale) -> f32 {
        let token = match self.options.size {
            ActionButtonSize::Xs => TokenName::BaseHeightExtraSmall,
            ActionButtonSize::S => TokenName::ComponentHeight75,
            ActionButtonSize::M => TokenName::ComponentHeight100,
            ActionButtonSize::L => TokenName::ComponentHeight200,
            ActionButtonSize::Xl => TokenName::ComponentHeight300,
        };
        resolve_length_or(Some(token), Theme::Light, scale, 32.0)
    }

    #[must_use]
    pub fn corner_radius(&self, scale: Scale) -> f32 {
        let token = match self.options.size {
            ActionButtonSize::Xs => TokenName::CornerRadiusMediumSizeExtraSmall,
            ActionButtonSize::S => TokenName::CornerRadiusMediumSizeSmall,
            ActionButtonSize::M => TokenName::CornerRadiusMediumSizeMedium,
            ActionButtonSize::L => TokenName::CornerRadiusMediumSizeLarge,
            ActionButtonSize::Xl => TokenName::CornerRadiusMediumSizeExtraLarge,
        };
        resolve_length_or(Some(token), Theme::Light, scale, 4.0)
    }

    #[must_use]
    pub fn font_size(&self, scale: Scale) -> f32 {
        match self.options.size {
            ActionButtonSize::Xs => {
                resolve_length_or(Some(TokenName::FontSize50), Theme::Light, scale, 11.0)
            }
            size => view::font(Size::from(size), scale),
        }
    }

    #[must_use]
    pub fn border_width(&self) -> f32 {
        let token = token_by_name("border-width-100");
        resolve_length_or(token, Theme::Light, Scale::Desktop, 1.0)
    }

    #[must_use]
    pub fn background_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        if self.is_disabled {
            return if self.is_quiet {
                [0.0, 0.0, 0.0, 0.0]
            } else {
                resolve_color_or(
                    token_by_name("gray-100"),
                    theme,
                    scale,
                    [0.9, 0.9, 0.9, 1.0],
                )
            };
        }

        if self.is_selected {
            if self.is_emphasized {
                return resolve_color_or(
                    token_by_name("accent-background-color-default"),
                    theme,
                    scale,
                    [0.15, 0.45, 0.9, 1.0],
                );
            }
            return resolve_color_or(
                token_by_name("gray-300"),
                theme,
                scale,
                [0.8, 0.8, 0.8, 1.0],
            );
        }

        if self.is_quiet && !self.hovered && !self.active && !self.focused {
            return [0.0, 0.0, 0.0, 0.0];
        }

        let token_str = if self.active || self.hovered {
            "gray-200"
        } else {
            "gray-100"
        };

        resolve_color_or(
            token_by_name(token_str),
            theme,
            scale,
            [0.95, 0.95, 0.95, 1.0],
        )
    }

    #[must_use]
    pub fn border_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        if self.is_quiet || self.is_disabled {
            return [0.0, 0.0, 0.0, 0.0];
        }

        let token_str = if self.active || self.focused || self.hovered {
            "gray-800"
        } else {
            "gray-400"
        };

        resolve_color_or(token_by_name(token_str), theme, scale, [0.6, 0.6, 0.6, 1.0])
    }

    #[must_use]
    pub fn content_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        if self.is_disabled {
            return resolve_color_or(
                token_by_name("disabled-content-color"),
                theme,
                scale,
                [0.6, 0.6, 0.6, 1.0],
            );
        }

        if self.is_selected && self.is_emphasized {
            return resolve_color_or(token_by_name("white"), theme, scale, [1.0, 1.0, 1.0, 1.0]);
        }

        let token_str = if self.active || self.hovered {
            "neutral-content-color-hover"
        } else {
            "neutral-content-color-default"
        };
        resolve_color_or(
            token_by_name(token_str),
            theme,
            scale,
            [0.15, 0.15, 0.15, 1.0],
        )
    }

    #[must_use]
    pub const fn accesskit_role(&self) -> Role {
        Role::Button
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActionButtonAction {
    SetHovered(bool),
    SetFocused(bool),
    SetActive(bool),
    ToggleSelected,
    Click,
}

#[derive(Debug, Default, Clone, Copy)]
pub struct ActionButton;

contixion_widgets_core::impl_interactive!(ActionButtonState, ActionButton, ActionButtonAction {
    set_hovered => SetHovered,
    set_active => SetActive,
    set_focused => SetFocused,
});

impl Reducer for ActionButton {
    type State = ActionButtonState;
    type Action = ActionButtonAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        debug_assert!(
            state.options.validate().is_ok(),
            "invalid ActionButtonOptions: {:?}",
            state.options.validate().err()
        );
        if state.is_disabled {
            return Effect::none();
        }

        match action {
            ActionButtonAction::SetHovered(h) => state.hovered = h,
            ActionButtonAction::SetFocused(f) => state.focused = f,
            ActionButtonAction::SetActive(a) => state.active = a,
            ActionButtonAction::ToggleSelected if !state.accepts_activation() => {}
            ActionButtonAction::ToggleSelected => {
                state.options.is_selected = !state.options.is_selected;
            }
            ActionButtonAction::Click => {}
        }

        Effect::none()
    }
}

impl ActionButtonState {
    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        debug_assert!(
            self.options.validate().is_ok(),
            "invalid ActionButtonOptions: {:?}",
            self.options.validate().err()
        );
        let h = self.height(scale);
        let fs = self.font_size(scale);
        let fg = self.content_color(theme, scale);
        let border = self.border_color(theme, scale);
        // アイコンが無いのにラベルを隠す組合せ (制約違反) では、release でも
        // 空のボタンにせずラベルを出す。
        let label = self
            .label
            .as_ref()
            .filter(|_| !self.options.hide_label || self.options.icon.is_none());
        let pad = if label.is_some() { 12.0 } else { 0.0 };
        let mut v = View::row()
            .height(h)
            .min_width(h)
            .pad_x(pad)
            .gap(8.0)
            .align_center()
            .justify_center()
            .fill(self.background_color(theme, scale))
            .radius(self.corner_radius(scale));
        if border[3] > 0.0 {
            v = v.border(self.border_width(), border);
        }
        if let Some(name) = self.options.icon {
            v = v.with(View::icon(name, fs * 1.15, fg).target(ActionButtonPart::Icon as u32));
        }
        if let Some(label) = label {
            v = v.with(
                View::text(label.clone(), fs, 700.0, fg).target(ActionButtonPart::Label as u32),
            );
        }
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn activation_toggles_selected() {
        let mut state = ActionButtonState::new();
        ActionButton.reduce(&mut state, ActionButtonAction::ToggleSelected);
        assert!(state.options.is_selected);
        ActionButton.reduce(&mut state, ActionButtonAction::ToggleSelected);
        assert!(!state.options.is_selected);
    }

    #[test]
    fn try_with_options_rejects_hidden_label_without_icon() {
        let hidden_without_icon = ActionButtonOptions {
            hide_label: true,
            ..ActionButtonOptions::default()
        };
        assert!(
            ActionButtonState::new()
                .try_with_options(hidden_without_icon)
                .is_err()
        );
        let icon_only = ActionButtonState::new()
            .with_icon(IconName::Add)
            .with_hide_label(true);
        assert!(icon_only.options.validate().is_ok());
        assert_eq!(icon_only.options.icon, Some(IconName::Add));
    }

    #[test]
    fn pending_ignores_activation_keeps_feedback() {
        let mut state = ActionButtonState::new();
        state.options.is_pending = true;
        ActionButton.reduce(&mut state, ActionButtonAction::ToggleSelected);
        assert!(!state.options.is_selected);
        ActionButton.reduce(&mut state, ActionButtonAction::SetHovered(true));
        assert!(state.hovered);
    }
}
