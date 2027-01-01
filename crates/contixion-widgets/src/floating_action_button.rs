//! `FloatingActionButtonState` (SDD). The diameter (56) and icon size (24) are not in SDD.

use accesskit::Role;
use contixion_icons::IconName;

use crate::common::{color_of, length_of};
use crate::tokens::{Scale, Theme, TokenName};
use crate::view::{self, View};

const DIAMETER: f32 = 56.0;
const ICON_SIZE: f32 = 24.0;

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
    pub const fn with_icon(mut self, icon: IconName) -> Self {
        self.icon = icon;
        self
    }

    #[must_use]
    pub fn with_label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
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
            .shadow(
                color_of(TokenName::FloatingActionButtonDropShadowColor, theme, scale),
                [
                    0.0,
                    length_of(TokenName::FloatingActionButtonDropShadowY, scale),
                ],
                length_of(TokenName::FloatingActionButtonDropShadowBlur, scale),
                0.0,
            )
            .align_center()
            .justify_center()
            .with(View::icon(self.icon, ICON_SIZE, view::white(theme, scale)))
    }
}
