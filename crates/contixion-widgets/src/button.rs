//! Button ウィジェット (SDD 準拠)。

use std::ops::{Deref, DerefMut};

use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_design_data::components::{
    ButtonOptions, ButtonPart, ButtonSize, ButtonState as SddButtonState, ButtonStyle,
};
pub use contixion_design_data::components::{ButtonStaticColor, ButtonVariant};
use contixion_icons::IconName;
use contixion_tokens::{Scale, Theme, TokenName, token_by_name};

use crate::common::{Size, resolve_color_or, resolve_length_or};
use crate::view::View;

pub type ButtonTreatment = ButtonStyle;

impl From<Size> for ButtonSize {
    fn from(size: Size) -> Self {
        match size {
            Size::S => Self::S,
            Size::M => Self::M,
            Size::L => Self::L,
            Size::XL => Self::Xl,
        }
    }
}

impl From<ButtonSize> for Size {
    fn from(size: ButtonSize) -> Self {
        match size {
            ButtonSize::S => Self::S,
            ButtonSize::M => Self::M,
            ButtonSize::L => Self::L,
            ButtonSize::Xl => Self::XL,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ButtonState {
    pub label: String,
    pub options: ButtonOptions,
    pub treatment: ButtonTreatment,
    pub disabled: bool,
    pub pending: bool,
    pub hovered: bool,
    pub focused: bool,
    pub active: bool,
    pub icon: Option<IconName>,
}

impl Default for ButtonState {
    fn default() -> Self {
        Self {
            label: String::new(),
            options: ButtonOptions {
                variant: ButtonVariant::Accent,
                style: ButtonStyle::Fill,
                size: ButtonSize::M,
                static_color: None,
                is_disabled: false,
                is_pending: false,
                is_label_hidden: false,
                icon: None,
            },
            treatment: ButtonStyle::Fill,
            disabled: false,
            pending: false,
            hovered: false,
            focused: false,
            active: false,
            icon: None,
        }
    }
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
    #[must_use]
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            ..Self::default()
        }
    }

    #[must_use]
    pub fn active_states(&self) -> Vec<SddButtonState> {
        let mut states = Vec::new();
        if self.disabled || self.options.is_disabled {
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

    #[must_use]
    pub fn effective_style(&self) -> ButtonStyle {
        if self.treatment == ButtonStyle::Outline || self.options.style == ButtonStyle::Outline {
            ButtonStyle::Outline
        } else {
            ButtonStyle::Fill
        }
    }

    #[must_use]
    pub const fn is_disabled_effective(&self) -> bool {
        self.disabled || self.options.is_disabled
    }

    #[must_use]
    pub fn background_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        if self.effective_style() == ButtonStyle::Outline {
            return [0.0, 0.0, 0.0, 0.0];
        }

        if self.is_disabled_effective() {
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
        if self.effective_style() == ButtonStyle::Fill {
            return [0.0, 0.0, 0.0, 0.0];
        }

        if self.is_disabled_effective() {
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
        if self.is_disabled_effective() {
            return resolve_color_or(
                token_by_name("disabled-content-color"),
                theme,
                scale,
                [0.6, 0.6, 0.6, 1.0],
            );
        }

        if self.effective_style() == ButtonStyle::Outline {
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

        resolve_color_or(token_by_name("white"), theme, scale, [1.0, 1.0, 1.0, 1.0])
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

impl Reducer for Button {
    type State = ButtonState;
    type Action = ButtonAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        if state.is_disabled_effective() {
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
        if self.effective_style() == ButtonStyle::Outline {
            v = v.border(self.border_width(), self.border_color(theme, scale));
        }
        if let Some(name) = self.icon {
            v = v.with(View::icon(name, fs * 1.15, fg).target(ButtonPart::Icon as u32));
        }
        v.with(View::text(self.label.clone(), fs, 700.0, fg).target(ButtonPart::Label as u32))
    }
}
