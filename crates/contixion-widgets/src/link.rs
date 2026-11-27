//! Link ウィジェット (SDD 準拠)。

use std::ops::{Deref, DerefMut};

use crate::tokens::{Scale, Theme, token_by_name};
use accesskit::Role;
use contixion_core::{Effect, Reducer};
pub use contixion_design_data::components::{
    LinkOptions, LinkPart, LinkState as SddLinkState, LinkStaticColor, LinkVariant,
};

use crate::common::{resolve_color_or, token_length};
use crate::view::{self, View};

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LinkState {
    pub text: String,
    pub href: String,
    pub options: LinkOptions,
    pub disabled: bool,
    pub hovered: bool,
    pub focused: bool,
    pub active: bool,
}

impl Deref for LinkState {
    type Target = LinkOptions;

    fn deref(&self) -> &Self::Target {
        &self.options
    }
}

impl DerefMut for LinkState {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.options
    }
}

impl LinkState {
    #[must_use]
    pub fn new(text: impl Into<String>, href: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            href: href.into(),
            options: LinkOptions::default(),
            disabled: false,
            hovered: false,
            focused: false,
            active: false,
        }
    }

    #[must_use]
    pub const fn with_variant(mut self, variant: LinkVariant) -> Self {
        self.options.variant = variant;
        self
    }

    #[must_use]
    pub const fn with_quiet(mut self, quiet: bool) -> Self {
        self.options.is_quiet = quiet;
        self
    }

    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    #[must_use]
    pub fn active_states(&self) -> Vec<SddLinkState> {
        let mut states = Vec::new();
        if self.hovered {
            states.push(SddLinkState::Hover);
        }
        if self.focused {
            states.push(SddLinkState::KeyboardFocus);
        }
        if self.active {
            states.push(SddLinkState::Down);
        }
        states
    }

    #[must_use]
    pub fn text_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        if let Some(static_color) = self.options.static_color {
            return match static_color {
                LinkStaticColor::White => [1.0, 1.0, 1.0, 1.0],
                LinkStaticColor::Black => [0.0, 0.0, 0.0, 1.0],
            };
        }

        if self.disabled {
            return resolve_color_or(
                token_by_name("disabled-content-color"),
                theme,
                scale,
                [0.6, 0.6, 0.6, 1.0],
            );
        }

        let token_str = match self.options.variant {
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

    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let color = self.text_color(theme, scale);
        let underline = if self.options.is_quiet && !self.hovered {
            view::CLEAR
        } else {
            color
        };
        let font = view::font(crate::common::Size::M, scale);
        let line = font * token_length("line-height-100", scale, 1.3);
        View::column()
            .target(LinkPart::Text as u32)
            .height(line)
            .radius(token_length("corner-radius-100", scale, 4.0))
            .stretch()
            .with(View::text(self.text.clone(), font, 400.0, color).height(line))
            .with(View::boxed().height(1.0).fill(underline))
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

contixion_widgets_core::impl_interactive!(LinkState, Link, LinkAction {
    set_hovered => SetHovered,
    set_active => SetActive,
    set_focused => SetFocused,
});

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
