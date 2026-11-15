//! Link ウィジェット (SWC 準拠)。

use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_tokens::{Scale, Theme, token_by_name};

use crate::common::resolve_color_or;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum LinkVariant {
    #[default]
    Primary,
    Secondary,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinkState {
    pub text: String,
    pub href: String,
    pub quiet: bool,
    pub variant: LinkVariant,
    pub disabled: bool,
    pub hovered: bool,
    pub focused: bool,
    pub active: bool,
}

impl Default for LinkState {
    fn default() -> Self {
        Self {
            text: String::new(),
            href: String::new(),
            quiet: false,
            variant: LinkVariant::Primary,
            disabled: false,
            hovered: false,
            focused: false,
            active: false,
        }
    }
}

impl LinkState {
    #[must_use]
    pub fn new(text: impl Into<String>, href: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            href: href.into(),
            ..Self::default()
        }
    }

    #[must_use]
    pub fn text_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        if self.disabled {
            return resolve_color_or(
                token_by_name("disabled-content-color"),
                theme,
                scale,
                [0.6, 0.6, 0.6, 1.0],
            );
        }

        let token_str = match self.variant {
            LinkVariant::Primary => {
                if self.active {
                    "accent-content-color-down"
                } else if self.focused {
                    "accent-content-color-key-focus"
                } else if self.hovered {
                    "accent-content-color-hover"
                } else {
                    "accent-content-color-default"
                }
            }
            LinkVariant::Secondary => {
                if self.active {
                    "neutral-content-color-down"
                } else if self.focused {
                    "neutral-content-color-key-focus"
                } else if self.hovered {
                    "neutral-content-color-hover"
                } else {
                    "neutral-content-color-default"
                }
            }
        };

        resolve_color_or(
            token_by_name(token_str),
            theme,
            scale,
            [0.15, 0.45, 0.9, 1.0],
        )
    }

    #[must_use]
    pub const fn accesskit_role(&self) -> Role {
        Role::Link
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LinkAction {
    SetHovered(bool),
    SetFocused(bool),
    SetActive(bool),
    Click,
}

#[derive(Debug, Default, Clone, Copy)]
pub struct Link;

impl Reducer for Link {
    type State = LinkState;
    type Action = LinkAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        if state.disabled {
            return Effect::none();
        }

        match action {
            LinkAction::SetHovered(h) => state.hovered = h,
            LinkAction::SetFocused(f) => state.focused = f,
            LinkAction::SetActive(a) => state.active = a,
            LinkAction::Click => {}
        }

        Effect::none()
    }
}

use crate::view::{self, View};

impl LinkState {
    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let color = self.text_color(theme, scale);
        let underline = if self.quiet && !self.hovered {
            view::CLEAR
        } else {
            color
        };
        View::column()
            .stretch()
            .with(View::text(
                self.text.clone(),
                view::font(crate::common::Size::M, scale),
                400.0,
                color,
            ))
            .with(View::boxed().height(1.0).fill(underline))
    }
}
