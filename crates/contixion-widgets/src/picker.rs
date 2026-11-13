//! Picker ウィジェット (SWC 準拠)。

use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_layout::{AUTO, Axis, LayoutKind, LayoutNode, Paint};
use contixion_tokens::{Scale, Theme, TokenName};

use crate::common::{Size, resolve_color_or, resolve_length_or};

#[derive(Debug, Clone, PartialEq)]
pub struct PickerState {
    pub selected_value: Option<String>,
    pub size: Size,
    pub open: bool,
    pub disabled: bool,
    pub quiet: bool,
    pub hovered: bool,
    pub focused: bool,
}

impl Default for PickerState {
    fn default() -> Self {
        Self {
            selected_value: None,
            size: Size::M,
            open: false,
            disabled: false,
            quiet: false,
            hovered: false,
            focused: false,
        }
    }
}

impl PickerState {
    pub fn new() -> Self {
        Self::default()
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

    pub fn text_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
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

    pub fn role(&self) -> Role {
        Role::ComboBox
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
        Paint::solid(self.text_color(theme, scale))
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum PickerAction {
    Select(String),
    ToggleOpen,
    Hover(bool),
    Focus(bool),
    SetDisabled(bool),
}

#[derive(Debug, Default, Clone, Copy)]
pub struct Picker;

impl Reducer for Picker {
    type State = PickerState;
    type Action = PickerAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        if state.disabled && !matches!(action, PickerAction::SetDisabled(_)) {
            return Effect::none();
        }
        match action {
            PickerAction::Select(val) => {
                state.selected_value = Some(val);
                state.open = false;
                Effect::none()
            }
            PickerAction::ToggleOpen => {
                state.open = !state.open;
                Effect::none()
            }
            PickerAction::Hover(h) => {
                state.hovered = h;
                Effect::none()
            }
            PickerAction::Focus(f) => {
                state.focused = f;
                Effect::none()
            }
            PickerAction::SetDisabled(d) => {
                state.disabled = d;
                Effect::none()
            }
        }
    }
}
