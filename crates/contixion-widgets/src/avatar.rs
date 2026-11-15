//! Avatar ウィジェット。

use crate::common::resolve_color_or;
use accesskit::Role;
use contixion_core::{Effect, Reducer};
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

#[derive(Debug, Clone, PartialEq, Eq)]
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
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub const fn size_token(&self) -> TokenName {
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

    #[must_use]
    pub fn dimension(&self, scale: Scale) -> f32 {
        match resolve(self.size_token(), Theme::Light, scale) {
            Some(TokenValue::Length(v)) => v,
            _ => 40.0,
        }
    }

    #[must_use]
    pub fn focus_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        resolve_color_or(
            Some(TokenName::FocusIndicatorColor),
            theme,
            scale,
            [0.29, 0.46, 1.0, 1.0],
        )
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::Image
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
            }
            AvatarAction::SetImageUrl(url) => {
                state.image_url = url;
            }
        }
        Effect::none()
    }
}

use crate::view::{self, View};

impl AvatarState {
    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let d = self.dimension(scale);
        let initial: String = self
            .alt_text
            .chars()
            .take(1)
            .flat_map(char::to_uppercase)
            .collect();
        View::row()
            .size(d, d)
            .radius(d / 2.0)
            .fill(view::gray(200, theme, scale))
            .align_center()
            .justify_center()
            .with(View::text(
                initial,
                d * 0.4,
                700.0,
                view::content_color(theme, scale, self.disabled),
            ))
    }
}
