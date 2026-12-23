//! `ColorControlState` (SDD `color-control` 準拠)。色の選択点。直径は `color-control-track-width`、白の縁で色を囲む。

use accesskit::Role;

use crate::common::length_of;
use crate::tokens::{Scale, Theme, TokenName};
use crate::view::{self, View};

const BORDER_WIDTH: f32 = 2.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ColorControlState {
    color: [f32; 4],
}

impl ColorControlState {
    #[must_use]
    pub const fn new(color: [f32; 4]) -> Self {
        Self { color }
    }

    #[must_use]
    pub const fn with_color(mut self, color: [f32; 4]) -> Self {
        self.color = color;
        self
    }

    #[must_use]
    pub fn diameter(scale: Scale) -> f32 {
        length_of(TokenName::ColorControlTrackWidth, scale)
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::GenericContainer
    }

    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let diameter = Self::diameter(scale);
        View::boxed()
            .size(diameter, diameter)
            .radius(diameter / 2.0)
            .fill(self.color)
            .border(BORDER_WIDTH, view::white(theme, scale))
    }
}
