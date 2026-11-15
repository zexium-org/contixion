//! Tooltip ウィジェット (SWC 準拠)。

use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_tokens::{Scale, Theme, TokenName, token_by_name};

use crate::common::{resolve_color_or, resolve_length_or};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum TooltipPlacement {
    #[default]
    Top,
    Bottom,
    Left,
    Right,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TooltipState {
    pub label: String,
    pub open: bool,
    pub placement: TooltipPlacement,
}

impl Default for TooltipState {
    fn default() -> Self {
        Self {
            label: String::new(),
            open: false,
            placement: TooltipPlacement::Top,
        }
    }
}

impl TooltipState {
    #[must_use]
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            ..Self::default()
        }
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
                state.label = lbl;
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
                self.label.clone(),
                view::font(crate::common::Size::S, scale),
                400.0,
                view::gray(50, theme, scale),
            ))
    }
}
