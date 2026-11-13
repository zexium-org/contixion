//! FieldLabel ウィジェット (SWC 準拠)。

use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_layout::{AUTO, Axis, LayoutKind, LayoutNode, Paint};
use contixion_tokens::{Scale, Theme, TokenName};

use crate::common::{Size, resolve_color_or, resolve_length_or};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum SideAligned {
    #[default]
    None,
    Start,
    End,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FieldLabelState {
    pub label: String,
    pub size: Size,
    pub required: bool,
    pub disabled: bool,
    pub side_aligned: SideAligned,
}

impl Default for FieldLabelState {
    fn default() -> Self {
        Self {
            label: String::new(),
            size: Size::M,
            required: false,
            disabled: false,
            side_aligned: SideAligned::None,
        }
    }
}

impl FieldLabelState {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            ..Self::default()
        }
    }

    pub fn min_height(&self, scale: Scale) -> f32 {
        let tok = match self.size {
            Size::S | Size::M => TokenName::ComponentHeight75,
            Size::L => TokenName::ComponentHeight100,
            Size::XL => TokenName::ComponentHeight200,
        };
        resolve_length_or(
            Some(tok),
            Theme::Light,
            scale,
            match self.size {
                Size::S | Size::M => 24.0,
                Size::L => 32.0,
                Size::XL => 40.0,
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
                Some(TokenName::NeutralSubduedContentColorDefault),
                theme,
                scale,
                [0.4, 0.4, 0.4, 1.0],
            )
        }
    }

    pub fn role(&self) -> Role {
        Role::Label
    }

    pub fn layout_node(&self, scale: Scale) -> LayoutNode {
        let min_h = self.min_height(scale);

        LayoutNode {
            kind: LayoutKind::Box as u32,
            axis: Axis::Row as u32,
            min: [AUTO, min_h],
            size: [AUTO, min_h],
            ..LayoutNode::default()
        }
    }

    pub fn paint(&self, theme: Theme, scale: Scale) -> Paint {
        Paint::solid(self.text_color(theme, scale))
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum FieldLabelAction {
    SetLabel(String),
    SetDisabled(bool),
    SetRequired(bool),
}

#[derive(Debug, Default, Clone, Copy)]
pub struct FieldLabel;

impl Reducer for FieldLabel {
    type State = FieldLabelState;
    type Action = FieldLabelAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            FieldLabelAction::SetLabel(label) => {
                state.label = label;
                Effect::none()
            }
            FieldLabelAction::SetDisabled(disabled) => {
                state.disabled = disabled;
                Effect::none()
            }
            FieldLabelAction::SetRequired(required) => {
                state.required = required;
                Effect::none()
            }
        }
    }
}
