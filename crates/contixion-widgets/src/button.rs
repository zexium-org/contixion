//! Button ウィジェット (SDD 準拠)。

use std::ops::{Deref, DerefMut};

use crate::tokens::{Scale, Theme, TokenName, token_by_name};
use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_design_data::OptionError;
use contixion_design_data::components::{
    ButtonOptions, ButtonPart, ButtonSize, ButtonState as SddButtonState, ButtonStyle,
};
pub use contixion_design_data::components::{ButtonStaticColor, ButtonVariant};
use contixion_icons::IconName;

use crate::common::{resolve_color_or, resolve_length_or};
use crate::view::{View, gray};

pub type ButtonTreatment = ButtonStyle;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ButtonState {
    pub label: String,
    pub options: ButtonOptions,
    pub hovered: bool,
    pub focused: bool,
    pub active: bool,
}

impl Deref for ButtonState {
    type Target = ButtonOptions;

    fn deref(&self) -> &Self::Target {
        &self.options
    }
}

impl DerefMut for ButtonState {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.options
    }
}

impl ButtonState {
    /// activate を受け付けるか。無効と pending は受け付けない (SDD 4.6 button 契約)。
    /// hover・focus・press の表示は pending 中も変わる。
    #[must_use]
    pub const fn accepts_activation(&self) -> bool {
        !self.options.is_disabled && !self.options.is_pending
    }

    #[must_use]
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            ..Self::default()
        }
    }

    /// 制約 (`ButtonOptions::validate`) に違反する組合せを拒否して option を差し替える。
    /// 外部入力から組み立てる場合はこちらを使う。
    ///
    /// # Errors
    ///
    /// 組合せが制約に違反する場合は、その説明を返す (状態は作らない)。
    pub fn try_with_options(mut self, options: ButtonOptions) -> Result<Self, OptionError> {
        options.validate()?;
        self.options = options;
        Ok(self)
    }

    /// option を差し替える。制約違反は debug ビルドで `view` / `reduce` が検出する。
    #[must_use]
    pub fn with_options(mut self, options: ButtonOptions) -> Self {
        self.options = options;
        self
    }

    #[must_use]
    pub const fn with_variant(mut self, variant: ButtonVariant) -> Self {
        self.options.variant = variant;
        self
    }

    #[must_use]
    pub const fn with_style(mut self, style: ButtonStyle) -> Self {
        self.options.style = style;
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
    pub const fn with_label_hidden(mut self, hidden: bool) -> Self {
        self.options.is_label_hidden = hidden;
        self
    }

    #[must_use]
    pub fn with_label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.options.is_disabled = disabled;
        self
    }

    #[must_use]
    pub const fn with_label_wrapped(mut self, label_wrapped: bool) -> Self {
        self.options.is_label_wrapped = label_wrapped;
        self
    }

    #[must_use]
    pub const fn with_pending(mut self, pending: bool) -> Self {
        self.options.is_pending = pending;
        self
    }

    #[must_use]
    pub fn with_size(mut self, size: impl Into<ButtonSize>) -> Self {
        self.options.size = size.into();
        self
    }

    #[must_use]
    pub const fn with_static_color(mut self, static_color: ButtonStaticColor) -> Self {
        self.options.static_color = Some(static_color);
        self
    }

    #[must_use]
    pub fn active_states(&self) -> Vec<SddButtonState> {
        let mut states = Vec::new();
        if self.options.is_disabled {
            states.push(SddButtonState::Disabled);
        }
        if self.hovered {
            states.push(SddButtonState::Hover);
        }
        if self.focused {
            states.push(SddButtonState::KeyboardFocus);
        }
        if self.active {
            states.push(SddButtonState::Down);
        }
        states
    }

    #[must_use]
    pub fn height(&self, scale: Scale) -> f32 {
        let token = match self.options.size {
            ButtonSize::S => TokenName::ComponentHeight75,
            ButtonSize::M => TokenName::ComponentHeight100,
            ButtonSize::L => TokenName::ComponentHeight200,
            ButtonSize::Xl => TokenName::ComponentHeight300,
        };
        resolve_length_or(Some(token), Theme::Light, scale, 32.0)
    }

    #[must_use]
    pub(crate) fn font_size(&self, scale: Scale) -> f32 {
        let token = match self.options.size {
            ButtonSize::S => TokenName::FontSize75,
            ButtonSize::M => TokenName::FontSize100,
            ButtonSize::L => TokenName::FontSize200,
            ButtonSize::Xl => TokenName::FontSize300,
        };
        resolve_length_or(Some(token), Theme::Light, scale, 14.0)
    }

    #[must_use]
    pub fn border_width(&self) -> f32 {
        let token = token_by_name("border-width-200");
        resolve_length_or(token, Theme::Light, Scale::Desktop, 2.0)
    }

    #[must_use]
    pub fn corner_radius(&self, scale: Scale) -> f32 {
        self.height(scale) / 2.0
    }

    #[must_use]
    pub fn min_width(&self, scale: Scale) -> f32 {
        let multiplier = resolve_length_or(
            token_by_name("button-minimum-width-multiplier"),
            Theme::Light,
            scale,
            2.25,
        );
        self.height(scale) * multiplier
    }

    #[must_use]
    pub(crate) fn padding_inline(&self, scale: Scale) -> f32 {
        let bw = self.border_width();
        match self.options.size {
            ButtonSize::S => resolve_length_or(
                token_by_name("component-pill-edge-to-text-75"),
                Theme::Light,
                scale,
                12.0,
            ),
            ButtonSize::M => {
                let v = resolve_length_or(
                    token_by_name("component-pill-edge-to-text-100"),
                    Theme::Light,
                    scale,
                    18.0,
                );
                (v - bw).max(0.0)
            }
            ButtonSize::L => {
                let v = resolve_length_or(
                    token_by_name("component-pill-edge-to-text-200"),
                    Theme::Light,
                    scale,
                    22.0,
                );
                (v - bw).max(0.0)
            }
            ButtonSize::Xl => {
                let v = resolve_length_or(
                    token_by_name("component-pill-edge-to-text-300"),
                    Theme::Light,
                    scale,
                    26.0,
                );
                (v - bw).max(0.0)
            }
        }
    }

    const fn is_outline(&self) -> bool {
        matches!(self.options.style, ButtonStyle::Outline)
    }

    #[must_use]
    pub fn background_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        if self.is_outline() {
            return [0.0, 0.0, 0.0, 0.0];
        }

        if self.options.is_disabled {
            return resolve_color_or(
                token_by_name("gray-100"),
                theme,
                scale,
                [0.9, 0.9, 0.9, 1.0],
            );
        }

        let token_str = match self.options.variant {
            ButtonVariant::Accent => {
                if self.active {
                    "accent-background-color-down"
                } else if self.focused {
                    "accent-background-color-key-focus"
                } else if self.hovered {
                    "accent-background-color-hover"
                } else {
                    "accent-background-color-default"
                }
            }
            ButtonVariant::Negative => {
                if self.active {
                    "negative-background-color-down"
                } else if self.focused {
                    "negative-background-color-key-focus"
                } else if self.hovered {
                    "negative-background-color-hover"
                } else {
                    "negative-background-color-default"
                }
            }
            ButtonVariant::Primary | ButtonVariant::Secondary => {
                if self.active {
                    "neutral-background-color-down"
                } else if self.focused {
                    "neutral-background-color-key-focus"
                } else if self.hovered {
                    "neutral-background-color-hover"
                } else {
                    "neutral-background-color-default"
                }
            }
        };

        resolve_color_or(
            token_by_name(token_str),
            theme,
            scale,
            [0.15, 0.45, 0.9, 1.0],
        )
    }

    #[must_use]
    pub fn border_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        if !self.is_outline() {
            return [0.0, 0.0, 0.0, 0.0];
        }

        if self.options.is_disabled {
            return resolve_color_or(
                token_by_name("gray-200"),
                theme,
                scale,
                [0.8, 0.8, 0.8, 1.0],
            );
        }

        let token_str = if self.active || self.focused || self.hovered {
            "gray-800"
        } else {
            "gray-300"
        };

        resolve_color_or(token_by_name(token_str), theme, scale, [0.5, 0.5, 0.5, 1.0])
    }

    #[must_use]
    pub fn content_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        if self.options.is_disabled {
            return resolve_color_or(
                token_by_name("disabled-content-color"),
                theme,
                scale,
                [0.6, 0.6, 0.6, 1.0],
            );
        }

        if self.is_outline() {
            let token_str = if self.active {
                "neutral-content-color-down"
            } else if self.focused {
                "neutral-content-color-key-focus"
            } else if self.hovered {
                "neutral-content-color-hover"
            } else {
                "neutral-content-color-default"
            };
            return resolve_color_or(token_by_name(token_str), theme, scale, [0.1, 0.1, 0.1, 1.0]);
        }

        match self.options.variant {
            ButtonVariant::Accent | ButtonVariant::Negative => {
                resolve_color_or(token_by_name("white"), theme, scale, [1.0, 1.0, 1.0, 1.0])
            }
            ButtonVariant::Primary | ButtonVariant::Secondary => gray(25, theme, scale),
        }
    }

    #[must_use]
    pub const fn accesskit_role(&self) -> Role {
        Role::Button
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ButtonAction {
    SetHovered(bool),
    SetFocused(bool),
    SetActive(bool),
    Click,
}

#[derive(Debug, Default, Clone, Copy)]
pub struct Button;

contixion_widgets_core::impl_interactive!(ButtonState, Button, ButtonAction {
    set_hovered => SetHovered,
    set_active => SetActive,
    set_focused => SetFocused,
});

impl Reducer for Button {
    type State = ButtonState;
    type Action = ButtonAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        debug_assert!(
            state.options.validate().is_ok(),
            "invalid ButtonOptions: {:?}",
            state.options.validate().err()
        );
        if state.options.is_disabled {
            return Effect::none();
        }

        match action {
            ButtonAction::SetHovered(h) => state.hovered = h,
            ButtonAction::SetFocused(f) => state.focused = f,
            ButtonAction::SetActive(a) => state.active = a,
            ButtonAction::Click => {}
        }

        Effect::none()
    }
}

impl ButtonState {
    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        debug_assert!(
            self.options.validate().is_ok(),
            "invalid ButtonOptions: {:?}",
            self.options.validate().err()
        );
        let fs = self.font_size(scale);
        let fg = self.content_color(theme, scale);
        let mut v = View::row()
            .height(self.height(scale))
            .min_width(self.min_width(scale))
            .pad_x(self.padding_inline(scale))
            .gap(8.0)
            .align_center()
            .justify_center()
            .fill(self.background_color(theme, scale))
            .radius(self.corner_radius(scale));
        if self.is_outline() {
            v = v.border(self.border_width(), self.border_color(theme, scale));
        }
        if let Some(name) = self.options.icon {
            v = v.with(View::icon(name, fs * 1.15, fg).target(ButtonPart::Icon as u32));
        }
        // アイコンが無いのにラベルを隠す組合せ (制約違反) では、release でも
        // 空のボタンにせずラベルを出す。
        if !self.options.is_label_hidden || self.options.icon.is_none() {
            v = v.with(
                View::text(self.label.clone(), fs, 700.0, fg).target(ButtonPart::Label as u32),
            );
        }
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pending_rejects_activation_keeps_feedback() {
        let mut state = ButtonState::new("Save");
        assert!(state.accepts_activation());
        state.options.is_pending = true;
        assert!(!state.accepts_activation());
        Button.reduce(&mut state, ButtonAction::SetHovered(true));
        assert!(state.hovered);
    }

    #[test]
    fn try_with_options_rejects_invalid_combinations() {
        let outline_accent = ButtonOptions {
            style: ButtonStyle::Outline,
            variant: ButtonVariant::Accent,
            ..ButtonOptions::default()
        };
        assert!(
            ButtonState::new("Save")
                .try_with_options(outline_accent)
                .is_err()
        );
        let icon_only_without_icon = ButtonOptions {
            is_label_hidden: true,
            ..ButtonOptions::default()
        };
        assert!(
            ButtonState::new("Save")
                .try_with_options(icon_only_without_icon)
                .is_err()
        );
        let icon_only = ButtonState::new("Save")
            .with_icon(IconName::Add)
            .with_label_hidden(true);
        assert!(icon_only.options.validate().is_ok());
        assert_eq!(icon_only.options.icon, Some(IconName::Add));
    }

    #[test]
    fn disabled_rejects_activation() {
        let mut state = ButtonState::new("Save");
        state.options.is_disabled = true;
        assert!(!state.accepts_activation());
    }
}
