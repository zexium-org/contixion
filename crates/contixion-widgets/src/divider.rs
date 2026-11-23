//! Divider ウィジェット (SDD 準拠)。

use std::ops::{Deref, DerefMut};

use accesskit::Role;
pub use contixion_design_data::components::{
    DividerOptions, DividerOrientation, DividerPart, DividerSize, DividerStaticColor,
};
use contixion_tokens::{Scale, Theme, TokenName, token_by_name};

use crate::common::{Size, resolve_color_or, resolve_length_or};
use crate::view::View;

impl From<Size> for DividerSize {
    fn from(size: Size) -> Self {
        match size {
            Size::S => Self::S,
            Size::M => Self::M,
            Size::L | Size::XL => Self::L,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DividerState {
    pub options: DividerOptions,
}

impl Deref for DividerState {
    type Target = DividerOptions;

    fn deref(&self) -> &Self::Target {
        &self.options
    }
}

impl DerefMut for DividerState {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.options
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
            options: DividerOptions {
                orientation: DividerOrientation::Vertical,
                ..DividerOptions::default()
            },
        }
    }

    #[must_use]
    pub fn with_size(mut self, size: impl Into<DividerSize>) -> Self {
        self.options.size = size.into();
        self
    }

    #[must_use]
    pub const fn with_orientation(mut self, orientation: DividerOrientation) -> Self {
        self.options.orientation = orientation;
        self
    }

    #[must_use]
    pub fn thickness(&self, scale: Scale) -> f32 {
        let token = match self.options.size {
            DividerSize::S => TokenName::DividerThicknessSmall,
            DividerSize::M => TokenName::DividerThicknessMedium,
            DividerSize::L => TokenName::DividerThicknessLarge,
        };
        resolve_length_or(Some(token), Theme::Light, scale, 2.0)
    }

    #[must_use]
    pub fn color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        if let Some(static_color) = self.options.static_color {
            return match static_color {
                DividerStaticColor::White => [1.0, 1.0, 1.0, 1.0],
                DividerStaticColor::Black => [0.0, 0.0, 0.0, 1.0],
            };
        }
        let token_str = match self.options.size {
            DividerSize::L => "gray-800",
            _ => "gray-300",
        };
        resolve_color_or(token_by_name(token_str), theme, scale, [0.8, 0.8, 0.8, 1.0])
    }

    #[must_use]
    pub const fn accesskit_role(&self) -> Role {
        Role::Splitter
    }

    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let t = self.thickness(scale);
        let line = View::boxed()
            .target(DividerPart::Line as u32)
            .fill(self.color(theme, scale));
        match self.options.orientation {
            DividerOrientation::Horizontal => line.height(t).min_width(48.0),
            DividerOrientation::Vertical => line.width(t).min_height(48.0),
        }
    }
}
