//! `ColorControlState` (SDD `color-control` 準拠)。色の選択点。直径は 24 (モバイル 30)、白の縁で色を囲む。

use accesskit::Role;

use crate::tokens::{Scale, Theme};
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
    pub const fn diameter(scale: Scale) -> f32 {
        match scale {
            Scale::Desktop => 24.0,
            Scale::Mobile => 30.0,
        }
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
