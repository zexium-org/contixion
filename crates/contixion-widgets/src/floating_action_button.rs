//! `FloatingActionButtonState` (SDD `floating-action-button` 準拠)。
//!
//! 円形の主操作。背景はアクセント色、アイコンは白。影は `rgba(0,0,0,0.15)`、縦 4、ぼかし 12。

use accesskit::Role;
use contixion_icons::IconName;

use crate::tokens::{Scale, Theme};
use crate::view::{self, View};

const DIAMETER: f32 = 56.0;
const ICON_SIZE: f32 = 24.0;
const SHADOW_COLOR: [f32; 4] = [0.0, 0.0, 0.0, 0.15];
const SHADOW_OFFSET: [f32; 2] = [0.0, 4.0];
const SHADOW_BLUR: f32 = 12.0;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FloatingActionButtonState {
    icon: IconName,
    pub label: String,
}

impl FloatingActionButtonState {
    #[must_use]
    pub fn new(icon: IconName, label: impl Into<String>) -> Self {
        Self {
            icon,
            label: label.into(),
        }
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::Button
    }

    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        View::row()
            .size(DIAMETER, DIAMETER)
            .radius(DIAMETER / 2.0)
            .fill(view::accent_color(theme, scale))
            .shadow(SHADOW_COLOR, SHADOW_OFFSET, SHADOW_BLUR, 0.0)
            .align_center()
            .justify_center()
            .with(View::icon(self.icon, ICON_SIZE, view::white(theme, scale)))
    }
}
