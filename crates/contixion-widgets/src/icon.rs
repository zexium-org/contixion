//! Icon ウィジェット (SWC 準拠)。

use accesskit::Role;
use contixion_tokens::{Scale, Theme, TokenName};

use crate::common::{Size, resolve_color_or, resolve_length_or};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IconState {
    pub name: String,
    pub size: Size,
    pub label: Option<String>,
}

impl Default for IconState {
    fn default() -> Self {
        Self {
            name: String::new(),
            size: Size::M,
            label: None,
        }
    }
}

impl IconState {
    #[must_use]
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            ..Self::default()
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

use crate::view::{self, View};

impl IconState {
    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        view::glyph(self.dimension(scale), Self::fill_color(theme, scale))
    }
}
