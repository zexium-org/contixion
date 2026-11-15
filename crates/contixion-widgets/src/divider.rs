//! Divider ウィジェット (SWC 準拠)。

use accesskit::Role;
use contixion_tokens::{Scale, Theme, TokenName, token_by_name};

use crate::common::{Size, resolve_color_or, resolve_length_or};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum DividerOrientation {
    #[default]
    Horizontal,
    Vertical,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DividerState {
    pub size: Size,
    pub orientation: DividerOrientation,
}

impl Default for DividerState {
    fn default() -> Self {
        Self {
            size: Size::M,
            orientation: DividerOrientation::Horizontal,
        }
    }
}

impl DividerState {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn vertical() -> Self {
        Self {
            orientation: DividerOrientation::Vertical,
            ..Self::default()
        }
    }

    #[must_use]
    pub const fn with_size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    #[must_use]
    pub fn thickness(&self, scale: Scale) -> f32 {
        let token = match self.size {
            Size::S => TokenName::DividerThicknessSmall,
            Size::M => TokenName::DividerThicknessMedium,
            Size::L | Size::XL => TokenName::DividerThicknessLarge,
        };
        resolve_length_or(Some(token), Theme::Light, scale, 2.0)
    }

    #[must_use]
    pub fn color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        let token_str = match self.size {
            Size::L | Size::XL => "gray-800",
            _ => "gray-300",
        };
        resolve_color_or(token_by_name(token_str), theme, scale, [0.8, 0.8, 0.8, 1.0])
    }

    #[must_use]
    pub const fn accesskit_role(&self) -> Role {
        Role::Splitter
    }
}

use crate::view::View;

impl DividerState {
    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let t = self.thickness(scale);
        let line = View::boxed().fill(self.color(theme, scale));
        match self.orientation {
            DividerOrientation::Horizontal => line.height(t).min_width(48.0),
            DividerOrientation::Vertical => line.width(t).min_height(48.0),
        }
    }
}
