//! Radio ウィジェット (SWC 準拠)。

use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_layout::{AUTO, Axis, LayoutKind, LayoutNode, Paint};
use contixion_tokens::{Scale, Theme, TokenName};

use crate::common::{Size, resolve_color_or, resolve_length_or};

#[derive(Debug, Clone, PartialEq)]
pub struct RadioState {
    pub label: String,
    pub size: Size,
    pub checked: bool,
    pub disabled: bool,
    pub emphasized: bool,
    pub invalid: bool,
    pub hovered: bool,
    pub focused: bool,
}

impl Default for RadioState {
    fn default() -> Self {
        Self {
            label: String::new(),
            size: Size::M,
            checked: false,
            disabled: false,
            emphasized: false,
            invalid: false,
            hovered: false,
            focused: false,
        }
    }
}

impl RadioState {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            ..Self::default()
        }
    }

    pub fn height(&self, scale: Scale) -> f32 {
        let tok = match self.size {
            Size::S => TokenName::ComponentHeight75,
            Size::M => TokenName::ComponentHeight100,
            Size::L => TokenName::ComponentHeight200,
            Size::XL => TokenName::ComponentHeight300,
        };
        resolve_length_or(
            Some(tok),
            Theme::Light,
            scale,
            match self.size {
                Size::S => 24.0,
                Size::M => 32.0,
                Size::L => 40.0,
                Size::XL => 48.0,
            },
        )
    }

    pub fn control_size(&self, scale: Scale) -> f32 {
        let tok = match self.size {
            Size::S => TokenName::RadioButtonControlSizeSmall,
            Size::M => TokenName::RadioButtonControlSizeMedium,
            Size::L => TokenName::RadioButtonControlSizeLarge,
            Size::XL => TokenName::RadioButtonControlSizeExtraLarge,
        };
        resolve_length_or(
            Some(tok),
            Theme::Light,
            scale,
            match self.size {
                Size::S => 12.0,
                Size::M => 14.0,
                Size::L => 16.0,
                Size::XL => 18.0,
            },
        )
    }

    pub fn content_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        if self.disabled {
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

    pub fn button_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        if self.disabled {
            resolve_color_or(
                Some(TokenName::DisabledContentColor),
                theme,
                scale,
                [0.55, 0.55, 0.55, 1.0],
            )
        } else if self.checked {
            if self.emphasized {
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

    pub fn role(&self) -> Role {
        Role::RadioButton
    }

    pub fn layout_node(&self, scale: Scale) -> LayoutNode {
        let height = self.height(scale);

        LayoutNode {
            kind: LayoutKind::Box as u32,
            axis: Axis::Row as u32,
            size: [AUTO, height],
            ..LayoutNode::default()
        }
    }

    pub fn paint(&self, theme: Theme, scale: Scale) -> Paint {
        Paint::solid(self.content_color(theme, scale))
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum RadioAction {
    Select,
    Hover(bool),
    Focus(bool),
    SetDisabled(bool),
}

#[derive(Debug, Default, Clone, Copy)]
pub struct Radio;

impl Reducer for Radio {
    type State = RadioState;
    type Action = RadioAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        if state.disabled {
            return Effect::none();
        }
        match action {
            RadioAction::Select => {
                state.checked = true;
                Effect::none()
            }
            RadioAction::Hover(h) => {
                state.hovered = h;
                Effect::none()
            }
            RadioAction::Focus(f) => {
                state.focused = f;
                Effect::none()
            }
            RadioAction::SetDisabled(d) => {
                state.disabled = d;
                Effect::none()
            }
        }
    }
}
