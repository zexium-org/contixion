//! Icon ウィジェット (SWC 準拠)。

use accesskit::Role;
use contixion_icons::IconName;
use contixion_tokens::{Scale, Theme, TokenName};

use crate::common::{Size, resolve_color_or, resolve_length_or};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IconState {
    pub name: IconName,
    pub size: Size,
    pub label: Option<String>,
}

impl IconState {
    #[must_use]
    pub const fn new(name: IconName) -> Self {
        Self {
            name,
            size: Size::M,
            label: None,
        }
    }

    #[must_use]
    pub const fn with_size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    #[must_use]
    pub fn with_label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    #[must_use]
    pub fn dimension(&self, scale: Scale) -> f32 {
        let token = match self.size {
            Size::S => TokenName::WorkflowIconSize75,
            Size::M => TokenName::WorkflowIconSize100,
            Size::L => TokenName::WorkflowIconSize200,
            Size::XL => TokenName::WorkflowIconSize300,
        };
        resolve_length_or(Some(token), Theme::Light, scale, 20.0)
    }

    #[must_use]
    pub(crate) fn fill_color(theme: Theme, scale: Scale) -> [f32; 4] {
        resolve_color_or(
            contixion_tokens::token_by_name("neutral-content-color-default"),
            theme,
            scale,
            [0.2, 0.2, 0.2, 1.0],
        )
    }

    #[must_use]
    pub const fn accesskit_role(&self) -> Role {
        if self.label.is_some() {
            Role::Image
        } else {
            Role::GenericContainer
        }
    }
}

use crate::view::View;

impl IconState {
    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        View::icon(
            self.name,
            self.dimension(scale),
            Self::fill_color(theme, scale),
        )
    }
}
