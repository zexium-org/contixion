//! HelpText ウィジェット (SWC 準拠)。

use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_layout::{AUTO, Axis, LayoutKind, LayoutNode, Paint};
use contixion_tokens::{Scale, Theme, TokenName};

use crate::common::{Size, resolve_color_or, resolve_length_or};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum HelpTextVariant {
    #[default]
    Neutral,
    Negative,
}

#[derive(Debug, Clone, PartialEq)]
pub struct HelpTextState {
    pub text: String,
    pub variant: HelpTextVariant,
    pub size: Size,
    pub disabled: bool,
    pub icon: bool,
}

impl Default for HelpTextState {
    fn default() -> Self {
        Self {
            text: String::new(),
            variant: HelpTextVariant::Neutral,
            size: Size::M,
            disabled: false,
            icon: false,
        }
    }
}

impl HelpTextState {
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            ..Self::default()
        }
    }

    pub fn with_variant(mut self, variant: HelpTextVariant) -> Self {
        self.variant = variant;
        self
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

    pub fn content_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        if self.disabled {
            resolve_color_or(
                Some(TokenName::DisabledContentColor),
                theme,
                scale,
                [0.55, 0.55, 0.55, 1.0],
            )
        } else {
            match self.variant {
                HelpTextVariant::Neutral => resolve_color_or(
                    Some(TokenName::NeutralSubduedContentColorDefault),
                    theme,
                    scale,
                    [0.4, 0.4, 0.4, 1.0],
                ),
                HelpTextVariant::Negative => resolve_color_or(
                    Some(TokenName::NegativeColor900),
                    theme,
                    scale,
                    [0.85, 0.15, 0.15, 1.0],
                ),
            }
        }
    }

    pub fn role(&self) -> Role {
        Role::Paragraph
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
        Paint::solid(self.content_color(theme, scale))
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum HelpTextAction {
    SetText(String),
    SetVariant(HelpTextVariant),
    SetDisabled(bool),
}

#[derive(Debug, Default, Clone, Copy)]
pub struct HelpText;

impl Reducer for HelpText {
    type State = HelpTextState;
    type Action = HelpTextAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            HelpTextAction::SetText(text) => {
                state.text = text;
                Effect::none()
            }
            HelpTextAction::SetVariant(v) => {
                state.variant = v;
                Effect::none()
            }
            HelpTextAction::SetDisabled(disabled) => {
                state.disabled = disabled;
                Effect::none()
            }
        }
    }
}
