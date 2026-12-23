//! Popover ウィジェット (SDD 準拠)。

use std::ops::{Deref, DerefMut};

use crate::tokens::{Scale, Theme, TokenName};
use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_design_data::components::PopoverOptions;
pub use contixion_design_data::components::PopoverPlacement;

use crate::common::{resolve_color_or, resolve_length_or};

#[derive(Debug, Clone, PartialEq, Default)]
pub struct PopoverState {
    pub options: PopoverOptions,
    pub open: bool,
}

impl Deref for PopoverState {
    type Target = PopoverOptions;
    fn deref(&self) -> &Self::Target {
        &self.options
    }
}

impl DerefMut for PopoverState {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.options
    }
}

impl PopoverState {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn with_options(mut self, options: PopoverOptions) -> Self {
        self.options = options;
        self
    }

    #[must_use]
    pub const fn with_open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    #[must_use]
    pub const fn with_placement(mut self, placement: PopoverPlacement) -> Self {
        self.options.placement = placement;
        self
    }

    #[must_use]
    pub const fn with_container_padding(mut self, padding: f64) -> Self {
        self.options.container_padding = padding;
        self
    }

    #[must_use]
    pub const fn with_cross_offset(mut self, offset: f64) -> Self {
        self.options.cross_offset = offset;
        self
    }

    #[must_use]
    pub const fn with_offset(mut self, offset: f64) -> Self {
        self.options.offset = offset;
        self
    }

    #[must_use]
    pub const fn with_width(mut self, width: f64) -> Self {
        self.options.width = Some(width);
        self
    }

    #[must_use]
    pub const fn with_height(mut self, height: f64) -> Self {
        self.options.height = Some(height);
        self
    }

    #[must_use]
    pub const fn with_hidden_tip(mut self, hidden: bool) -> Self {
        self.options.hide_tip = hidden;
        self
    }

    #[must_use]
    pub fn tip_height(&self, scale: Scale) -> f32 {
        resolve_length_or(Some(TokenName::PopoverTipHeight), Theme::Light, scale, 8.0)
    }

    #[must_use]
    pub fn tip_width(&self, scale: Scale) -> f32 {
        resolve_length_or(Some(TokenName::PopoverTipWidth), Theme::Light, scale, 16.0)
    }

    #[must_use]
    pub fn content_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        resolve_color_or(
            Some(TokenName::NeutralContentColorDefault),
            theme,
            scale,
            [0.15, 0.15, 0.15, 1.0],
        )
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::Group
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PopoverAction {
    Open,
    Close,
    Toggle,
    SetPlacement(PopoverPlacement),
}

#[derive(Debug, Default, Clone, Copy)]
pub struct Popover;

impl Reducer for Popover {
    type State = PopoverState;
    type Action = PopoverAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            PopoverAction::Open => {
                state.open = true;
            }
            PopoverAction::Close => {
                state.open = false;
            }
            PopoverAction::Toggle => {
                state.open = !state.open;
            }
            PopoverAction::SetPlacement(p) => {
                state.options.placement = p;
            }
        }
        Effect::none()
    }
}

use crate::view::{self, View};

impl PopoverState {
    #[must_use]
    pub fn view_with(&self, theme: Theme, scale: Scale, content: Vec<View>) -> View {
        if !self.open {
            return View::empty();
        }
        view::surface(theme, scale)
            .min_size(120.0, 64.0)
            .pad_all(16.0)
            .gap(8.0)
            .with_all(content)
    }

    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        self.view_with(theme, scale, Vec::new())
    }
}
