//! Button ウィジェット (SWC 準拠)。

use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_layout::{AUTO, Align, Axis, Justify, LayoutKind, LayoutNode, Paint};
use contixion_tokens::{Scale, Theme, TokenName, token_by_name};

use crate::common::{Size, resolve_color_or, resolve_length_or};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ButtonVariant {
    #[default]
    Accent,
    Primary,
    Secondary,
    Negative,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ButtonTreatment {
    #[default]
    Fill,
    Outline,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ButtonStaticColor {
    White,
    Black,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ButtonState {
    pub label: String,
    pub variant: ButtonVariant,
    pub treatment: ButtonTreatment,
    pub size: Size,
    pub static_color: Option<ButtonStaticColor>,
    pub disabled: bool,
    pub pending: bool,
    pub hovered: bool,
    pub focused: bool,
    pub active: bool,
    pub icon: Option<String>,
}

impl Default for ButtonState {
    fn default() -> Self {
        Self {
            label: String::new(),
            variant: ButtonVariant::Accent,
            treatment: ButtonTreatment::Fill,
            size: Size::M,
            static_color: None,
            disabled: false,
            pending: false,
            hovered: false,
            focused: false,
            active: false,
            icon: None,
        }
    }
}

impl ButtonState {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            ..Self::default()
        }
    }

    pub fn height(&self, scale: Scale) -> f32 {
        let token = match self.size {
            Size::S => TokenName::ComponentHeight75,
            Size::M => TokenName::ComponentHeight100,
            Size::L => TokenName::ComponentHeight200,
            Size::XL => TokenName::ComponentHeight300,
        };
        resolve_length_or(Some(token), Theme::Light, scale, 32.0)
    }

    pub fn font_size(&self, scale: Scale) -> f32 {
        let token = match self.size {
            Size::S => TokenName::FontSize75,
            Size::M => TokenName::FontSize100,
            Size::L => TokenName::FontSize200,
            Size::XL => TokenName::FontSize300,
        };
        resolve_length_or(Some(token), Theme::Light, scale, 14.0)
    }

    pub fn border_width(&self) -> f32 {
        let token = token_by_name("border-width-200");
        resolve_length_or(token, Theme::Light, Scale::Desktop, 2.0)
    }

    pub fn corner_radius(&self, scale: Scale) -> f32 {
        self.height(scale) / 2.0
    }

    pub fn min_width(&self, scale: Scale) -> f32 {
        let multiplier = resolve_length_or(
            token_by_name("button-minimum-width-multiplier"),
            Theme::Light,
            scale,
            2.25,
        );
        self.height(scale) * multiplier
    }

    pub fn padding_inline(&self, scale: Scale) -> f32 {
        let bw = self.border_width();
        match self.size {
            Size::S => resolve_length_or(
                token_by_name("component-pill-edge-to-text-75"),
                Theme::Light,
                scale,
                12.0,
            ),
            Size::M => {
                let v = resolve_length_or(
                    token_by_name("component-pill-edge-to-text-100"),
                    Theme::Light,
                    scale,
                    18.0,
                );
                (v - bw).max(0.0)
            }
            Size::L => {
                let v = resolve_length_or(
                    token_by_name("component-pill-edge-to-text-200"),
                    Theme::Light,
                    scale,
                    22.0,
                );
                (v - bw).max(0.0)
            }
            Size::XL => {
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

    pub fn background_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        if self.treatment == ButtonTreatment::Outline {
            return [0.0, 0.0, 0.0, 0.0];
        }

        if self.disabled {
            return resolve_color_or(
                token_by_name("gray-100"),
                theme,
                scale,
                [0.9, 0.9, 0.9, 1.0],
            );
        }

        let token_str = match self.variant {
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

    pub fn border_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        if self.treatment == ButtonTreatment::Fill {
            return [0.0, 0.0, 0.0, 0.0];
        }

        if self.disabled {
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

    pub fn content_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        if self.disabled {
            return resolve_color_or(
                token_by_name("disabled-content-color"),
                theme,
                scale,
                [0.6, 0.6, 0.6, 1.0],
            );
        }

        if self.treatment == ButtonTreatment::Outline {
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

    pub fn layout_node(&self, scale: Scale) -> LayoutNode {
        let h = self.height(scale);
        let min_w = self.min_width(scale);
        let pad = self.padding_inline(scale);
        let bw = if self.treatment == ButtonTreatment::Outline {
            self.border_width()
        } else {
            0.0
        };

        LayoutNode {
            kind: LayoutKind::Stack as u32,
            axis: Axis::Row as u32,
            align: Align::Center as u32,
            justify: Justify::Center as u32,
            size: [AUTO, h],
            min: [min_w, h],
            padding: [pad, 0.0, pad, 0.0],
            border: [bw; 4],
            ..LayoutNode::default()
        }
    }

    pub fn paint(&self, theme: Theme, scale: Scale) -> Paint {
        let r = self.corner_radius(scale);
        let bg = self.background_color(theme, scale);
        let border = self.border_color(theme, scale);

        Paint {
            border_color: border,
            corner_radius: [r; 4],
            ..Paint::solid(bg)
        }
    }

    pub fn accesskit_role(&self) -> Role {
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
        if state.disabled {
            return Effect::none();
        }

        match action {
            ButtonAction::SetHovered(h) => state.hovered = h,
            ButtonAction::SetFocused(f) => state.focused = f,
            ButtonAction::SetActive(a) => state.active = a,
            ButtonAction::Click => {
                // Click action
            }
        }

        Effect::none()
    }
}
