//! Avatar ウィジェット。

use crate::common::resolve_color_or;
use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_layout::{Axis, LayoutKind, LayoutNode, Paint};
use contixion_tokens::{Scale, Theme, TokenName, TokenValue, resolve};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AvatarSize {
    Size50,
    Size100,
    Size200,
    Size300,
    Size400,
    #[default]
    Size500,
    Size600,
    Size700,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AvatarState {
    pub image_url: Option<String>,
    pub alt_text: String,
    pub size: AvatarSize,
    pub disabled: bool,
}

impl Default for AvatarState {
    fn default() -> Self {
        Self {
            image_url: None,
            alt_text: String::new(),
            size: AvatarSize::Size500,
            disabled: false,
        }
    }
}

impl AvatarState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn size_token(&self) -> TokenName {
        match self.size {
            AvatarSize::Size50 => TokenName::AvatarSize50,
            AvatarSize::Size100 => TokenName::AvatarSize100,
            AvatarSize::Size200 => TokenName::AvatarSize200,
            AvatarSize::Size300 => TokenName::AvatarSize300,
            AvatarSize::Size400 => TokenName::AvatarSize400,
            AvatarSize::Size500 => TokenName::AvatarSize500,
            AvatarSize::Size600 => TokenName::AvatarSize600,
            AvatarSize::Size700 => TokenName::AvatarSize700,
        }
    }

    pub fn dimension(&self, scale: Scale) -> f32 {
        match resolve(self.size_token(), Theme::Light, scale) {
            Some(TokenValue::Length(v)) => v,
            _ => 40.0,
        }
    }

    pub fn focus_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        resolve_color_or(
            Some(TokenName::FocusIndicatorColor),
            theme,
            scale,
            [0.29, 0.46, 1.0, 1.0],
        )
    }

    pub fn role(&self) -> Role {
        Role::Image
    }

    pub fn layout_node(&self, scale: Scale) -> LayoutNode {
        let dim = self.dimension(scale);
        LayoutNode {
            kind: LayoutKind::Box as u32,
            axis: Axis::Row as u32,
            size: [dim, dim],
            ..LayoutNode::default()
        }
    }

    pub fn paint(&self, theme: Theme, scale: Scale) -> Paint {
        Paint::solid(self.focus_color(theme, scale))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AvatarAction {
    SetDisabled(bool),
    SetImageUrl(Option<String>),
}

pub struct Avatar;

impl Reducer for Avatar {
    type State = AvatarState;
    type Action = AvatarAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            AvatarAction::SetDisabled(disabled) => {
                state.disabled = disabled;
                Effect::none()
            }
            AvatarAction::SetImageUrl(url) => {
                state.image_url = url;
                Effect::none()
            }
        }
    }
}
