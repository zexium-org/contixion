//! `ColorLoupe` ウィジェット (SDD `color-loupe` 準拠)。つまみの上に出して、いまの色を大きく見せる吹き出し。
//!
//! 幅 `color-loupe-width`、高さ `color-loupe-height`、外縁 `color-loupe-outer-border(-width)`、
//! 内縁 `color-loupe-inner-border(-width)`、影 `color-loupe-drop-shadow-*`。つまみとの間隔は
//! `color-loupe-bottom-to-color-handle`。形は角丸の長方形で、先の尖った吹き出しの輪郭は描かない。
//! 色は `color` (RGBA) が保持し、SDD の `color` (トークン参照) は使わない。

use crate::tokens::{Scale, Theme};
use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_design_data::components::{ColorLoupeOptions, ColorLoupePart};

use crate::common::token_length;
use crate::view::{self, View};

#[derive(Debug, Clone, PartialEq)]
pub struct ColorLoupeState {
    pub color: [f32; 4],
    pub options: ColorLoupeOptions,
    open: bool,
}

impl ColorLoupeState {
    #[must_use]
    pub fn new(color: [f32; 4]) -> Self {
        Self {
            color,
            options: ColorLoupeOptions::default(),
            open: false,
        }
    }

    #[must_use]
    pub const fn with_open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    #[must_use]
    pub const fn is_open(&self) -> bool {
        self.open
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::GenericContainer
    }

    /// 吹き出しの下端からつまみまでの間隔。
    #[must_use]
    pub fn bottom_to_handle(&self, scale: Scale) -> f32 {
        token_length("color-loupe-bottom-to-color-handle", scale, 12.0)
    }

    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        if !self.open {
            return View::empty();
        }
        let width = token_length("color-loupe-width", scale, 48.0);
        let height = token_length("color-loupe-height", scale, 64.0);
        let outer = token_length("color-loupe-outer-border-width", scale, 2.0);
        let inner = token_length("color-loupe-inner-border-width", scale, 1.0);
        View::boxed()
            .size(width, height)
            .radius(width / 2.0)
            .border(
                outer,
                view::token_color("color-loupe-outer-border", theme, scale),
            )
            .target(ColorLoupePart::Container as u32)
            .shadow(
                view::token_color("color-loupe-drop-shadow-color", theme, scale),
                [0.0, token_length("color-loupe-drop-shadow-y", scale, 2.0)],
                token_length("color-loupe-drop-shadow-blur", scale, 8.0),
                0.0,
            )
            .with(
                View::boxed()
                    .size(width, height)
                    .radius(width / 2.0)
                    .target(ColorLoupePart::Fill as u32)
                    .fill(if self.options.has_fill {
                        self.color
                    } else {
                        view::CLEAR
                    })
                    .border(
                        inner,
                        view::token_color("color-loupe-inner-border", theme, scale),
                    ),
            )
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ColorLoupeAction {
    Open,
    Close,
    SetColor([f32; 4]),
}

#[derive(Debug, Default, Clone, Copy)]
pub struct ColorLoupe;

impl Reducer for ColorLoupe {
    type State = ColorLoupeState;
    type Action = ColorLoupeAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            ColorLoupeAction::Open => state.open = true,
            ColorLoupeAction::Close => state.open = false,
            ColorLoupeAction::SetColor(color) => state.color = color,
        }
        Effect::none()
    }
}
