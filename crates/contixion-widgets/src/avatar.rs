//! Avatar ウィジェット (SDD 準拠)。
//!
//! `AvatarSize` は SDD の数値段階 (`N50` .. `N1500`)。トークンがある `N700` までを解決し、それより大きい段階は `N700` の寸法を使う。

use std::ops::{Deref, DerefMut};

use crate::tokens::{Scale, Theme, TokenName, TokenValue, resolve};
use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_design_data::components::AvatarOptions;
pub use contixion_design_data::components::AvatarSize;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct AvatarState {
    pub options: AvatarOptions,
    pub image_url: Option<String>,
    pub alt_text: String,
}

impl Deref for AvatarState {
    type Target = AvatarOptions;
    fn deref(&self) -> &Self::Target {
        &self.options
    }
}

impl DerefMut for AvatarState {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.options
    }
}

impl AvatarState {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub(crate) const fn size_token(&self) -> TokenName {
        match self.options.size {
            AvatarSize::N50 => TokenName::AvatarSize50,
            AvatarSize::N75 | AvatarSize::N100 => TokenName::AvatarSize100,
            AvatarSize::N200 => TokenName::AvatarSize200,
            AvatarSize::N300 => TokenName::AvatarSize300,
            AvatarSize::N400 => TokenName::AvatarSize400,
            AvatarSize::N500 => TokenName::AvatarSize500,
            AvatarSize::N600 => TokenName::AvatarSize600,
            _ => TokenName::AvatarSize700,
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
                state.options.is_disabled = disabled;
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
                view::content_color(theme, scale, self.is_disabled),
            ))
    }
}
