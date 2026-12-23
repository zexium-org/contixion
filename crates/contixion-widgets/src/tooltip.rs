//! Tooltip ウィジェット (SDD 準拠)。

use contixion_design_data::components::TooltipVariant;
use std::ops::{Deref, DerefMut};

use crate::tokens::{Scale, Theme, TokenName, token_by_name};
use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_design_data::components::TooltipOptions;
pub use contixion_design_data::components::TooltipPlacement;

use crate::common::{resolve_color_or, resolve_length_or};

#[derive(Debug, Clone, PartialEq, Default)]
pub struct TooltipState {
    pub options: TooltipOptions,
    pub open: bool,
}

impl Deref for TooltipState {
    type Target = TooltipOptions;
    fn deref(&self) -> &Self::Target {
        &self.options
    }
}

impl DerefMut for TooltipState {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.options
    }
}

impl TooltipState {
    #[must_use]
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            options: TooltipOptions {
                label: Some(label.into()),
                ..TooltipOptions::default()
            },
            open: false,
        }
    }

    #[must_use]
    pub fn with_options(mut self, options: TooltipOptions) -> Self {
        self.options = options;
        self
    }

    #[must_use]
    pub const fn with_open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    #[must_use]
    pub fn with_label(mut self, label: impl Into<String>) -> Self {
        self.options.label = Some(label.into());
        self
    }

    #[must_use]
    pub const fn with_placement(mut self, placement: TooltipPlacement) -> Self {
        self.options.placement = placement;
        self
    }

    #[must_use]
    pub const fn with_variant(mut self, variant: TooltipVariant) -> Self {
        self.options.variant = variant;
        self
    }

    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.options.is_disabled = disabled;
        self
    }

    #[must_use]
    pub const fn with_should_flip(mut self, should_flip: bool) -> Self {
        self.options.should_flip = should_flip;
        self
    }

    #[must_use]
    pub const fn with_container_padding(mut self, padding: f64) -> Self {
        self.options.container_padding = padding;
        self
    }

    #[must_use]
    pub const fn with_max_width(mut self, max_width: f64) -> Self {
        self.options.max_width = max_width;
        self
    }

    #[must_use]
    pub const fn with_offset(mut self, offset: f64) -> Self {
        self.options.offset = offset;
        self
    }

    #[must_use]
    pub fn max_width(&self, scale: Scale) -> f32 {
        resolve_length_or(
            Some(TokenName::TooltipMaximumWidth),
            Theme::Light,
            scale,
            match scale {
                Scale::Desktop => 160.0,
                Scale::Mobile => 200.0,
            },
        )
    }

    #[must_use]
    pub fn tip_height(&self, scale: Scale) -> f32 {
        resolve_length_or(
            Some(TokenName::TooltipTipHeight),
            Theme::Light,
            scale,
            match scale {
                Scale::Desktop => 5.0,
                Scale::Mobile => 6.0,
            },
        )
    }

    #[must_use]
    pub fn tip_width(&self, scale: Scale) -> f32 {
        resolve_length_or(
            Some(TokenName::TooltipTipWidth),
            Theme::Light,
            scale,
            match scale {
                Scale::Desktop => 10.0,
                Scale::Mobile => 12.0,
            },
        )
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
        Role::Tooltip
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TooltipAction {
    Open,
    Close,
    Toggle,
    SetLabel(String),
}

#[derive(Debug, Default, Clone, Copy)]
pub struct Tooltip;

impl Reducer for Tooltip {
    type State = TooltipState;
    type Action = TooltipAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            TooltipAction::Open => {
                state.open = true;
            }
            TooltipAction::Close => {
                state.open = false;
            }
            TooltipAction::Toggle => {
                state.open = !state.open;
            }
            TooltipAction::SetLabel(lbl) => {
                state.options.label = Some(lbl);
            }
        }
        Effect::none()
    }
}

use crate::view::{self, View};

impl TooltipState {
    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        if !self.open {
            return View::empty();
        }
        View::row()
            .min_height(24.0)
            .max_width(self.max_width(scale))
            .pad_x(8.0)
            .align_center()
            .fill(view::gray(800, theme, scale))
            .radius(resolve_length_or(
                token_by_name("corner-radius-75"),
                Theme::Light,
                scale,
                4.0,
            ))
            .with(View::text(
                self.label.as_deref().unwrap_or_default(),
                view::font(crate::common::Size::S, scale),
                400.0,
                view::gray(50, theme, scale),
            ))
    }
}
