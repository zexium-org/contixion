//! ActionButton ウィジェット (SWC 準拠)。

use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_layout::{AUTO, Align, Axis, Justify, LayoutKind, LayoutNode, Paint};
use contixion_tokens::{Scale, Theme, TokenName, token_by_name};

use crate::common::{Size, resolve_color_or, resolve_length_or};

#[derive(Debug, Clone, PartialEq)]
pub struct ActionButtonState {
    pub label: Option<String>,
    pub icon: Option<String>,
    pub size: Size,
    pub quiet: bool,
    pub emphasized: bool,
    pub selected: bool,
    pub disabled: bool,
    pub hovered: bool,
    pub focused: bool,
    pub active: bool,
}

impl Default for ActionButtonState {
    fn default() -> Self {
        Self {
            label: None,
            icon: None,
            size: Size::M,
            quiet: false,
            emphasized: false,
            selected: false,
            disabled: false,
            hovered: false,
            focused: false,
            active: false,
        }
    }
}

impl ActionButtonState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn with_icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = Some(icon.into());
        self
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

    pub fn corner_radius(&self, scale: Scale) -> f32 {
        let token = match self.size {
            Size::S => token_by_name("corner-radius-75"),
            Size::M => token_by_name("corner-radius-100"),
            Size::L => token_by_name("corner-radius-200"),
            Size::XL => token_by_name("corner-radius-300"),
        };
        resolve_length_or(token, Theme::Light, scale, 4.0)
    }

    pub fn border_width(&self) -> f32 {
        let token = token_by_name("border-width-100");
        resolve_length_or(token, Theme::Light, Scale::Desktop, 1.0)
    }

    pub fn background_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        if self.disabled {
            return if self.quiet {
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

        if self.selected {
            if self.emphasized {
                return resolve_color_or(
                    token_by_name("accent-background-color-default"),
                    theme,
                    scale,
                    [0.15, 0.45, 0.9, 1.0],
                );
            } else {
                return resolve_color_or(
                    token_by_name("gray-300"),
                    theme,
                    scale,
                    [0.8, 0.8, 0.8, 1.0],
                );
            }
        }

        if self.quiet && !self.hovered && !self.active && !self.focused {
            return [0.0, 0.0, 0.0, 0.0];
        }

        let token_str = if self.active {
            "gray-300"
        } else if self.hovered || self.focused {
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

    pub fn border_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        if self.quiet || self.disabled {
            return [0.0, 0.0, 0.0, 0.0];
        }

        let token_str = if self.active || self.focused || self.hovered {
            "gray-800"
        } else {
            "gray-400"
        };

        resolve_color_or(token_by_name(token_str), theme, scale, [0.6, 0.6, 0.6, 1.0])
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

        if self.selected && self.emphasized {
            return resolve_color_or(token_by_name("white"), theme, scale, [1.0, 1.0, 1.0, 1.0]);
        }

        resolve_color_or(
            token_by_name("neutral-content-color-default"),
            theme,
            scale,
            [0.15, 0.15, 0.15, 1.0],
        )
    }

    pub fn layout_node(&self, scale: Scale) -> LayoutNode {
        let h = self.height(scale);
        let bw = if self.quiet { 0.0 } else { self.border_width() };
        let pad = match self.size {
            Size::S => 8.0,
            Size::M => 10.0,
            Size::L => 12.0,
            Size::XL => 14.0,
        };

        LayoutNode {
            kind: LayoutKind::Stack as u32,
            axis: Axis::Row as u32,
            align: Align::Center as u32,
            justify: Justify::Center as u32,
            size: [AUTO, h],
            min: [h, h],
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
pub enum ActionButtonAction {
    SetHovered(bool),
    SetFocused(bool),
    SetActive(bool),
    ToggleSelected,
    Click,
}

#[derive(Debug, Default, Clone, Copy)]
pub struct ActionButton;

impl Reducer for ActionButton {
    type State = ActionButtonState;
    type Action = ActionButtonAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        if state.disabled {
            return Effect::none();
        }

        match action {
            ActionButtonAction::SetHovered(h) => state.hovered = h,
            ActionButtonAction::SetFocused(f) => state.focused = f,
            ActionButtonAction::SetActive(a) => state.active = a,
            ActionButtonAction::ToggleSelected => state.selected = !state.selected,
            ActionButtonAction::Click => {}
        }

        Effect::none()
    }
}
