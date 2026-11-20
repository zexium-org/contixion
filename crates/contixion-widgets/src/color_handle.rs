//! `ColorHandle` ウィジェット (SWC)。色の面や輪の上でつまみとなる円。
//!
//! 直径は `color-handle-size`、フォーカス時は `color-handle-size-key-focus`。縁は内側の白
//! (`color-handle-border-width`) と、外縁と内縁の黒 (`color-handle-{outer,inner}-border-*`)。
//! 影は `color-handle-drop-shadow-*` が 0 のため描かない。

use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_tokens::{Scale, Theme};

use crate::common::token_length;
use crate::view::{self, View};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ColorHandleState {
    pub color: [f32; 4],
    focused: bool,
    disabled: bool,
}

impl ColorHandleState {
    #[must_use]
    pub const fn new(color: [f32; 4]) -> Self {
        Self {
            color,
            focused: false,
            disabled: false,
        }
    }

    #[must_use]
    pub const fn is_focused(&self) -> bool {
        self.focused
    }

    #[must_use]
    pub const fn is_disabled(&self) -> bool {
        self.disabled
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::GenericContainer
    }

    /// 直径。フォーカス中は大きくなる。
    #[must_use]
    pub fn diameter(&self, scale: Scale) -> f32 {
        if self.focused {
            token_length("color-handle-size-key-focus", scale, 32.0)
        } else {
            token_length("color-handle-size", scale, 16.0)
        }
    }

    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let size = self.diameter(scale);
        let border = token_length("color-handle-border-width", scale, 2.0);
        let edge = |name: &str, opacity: &str, width: &str, inset: f32, fallback: f32| {
            let base = view::token_color(name, theme, scale);
            let color = [
                base[0],
                base[1],
                base[2],
                token_length(opacity, scale, 0.42),
            ];
            view::ring(
                2.0f32.mul_add(-inset, size),
                token_length(width, scale, fallback),
                color,
            )
            .at(inset, inset)
        };
        let fill = if self.disabled {
            view::token_color("disabled-background-color", theme, scale)
        } else {
            self.color
        };
        View::boxed()
            .size(size, size)
            .radius(size / 2.0)
            .fill(fill)
            .with(view::ring(size, border, view::white(theme, scale)))
            .with(edge(
                "color-handle-outer-border-color",
                "color-handle-outer-border-opacity",
                "color-handle-outer-border-width",
                0.0,
                1.0,
            ))
            .with(edge(
                "color-handle-inner-border-color",
                "color-handle-inner-border-opacity",
                "color-handle-inner-border-width",
                border,
                1.0,
            ))
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ColorHandleAction {
    SetColor([f32; 4]),
    SetFocused(bool),
    /// 無効にするとフォーカスを失う。
    SetDisabled(bool),
}

#[derive(Debug, Default, Clone, Copy)]
pub struct ColorHandle;

impl Reducer for ColorHandle {
    type State = ColorHandleState;
    type Action = ColorHandleAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            ColorHandleAction::SetColor(color) => state.color = color,
            ColorHandleAction::SetFocused(focused) => {
                state.focused = focused && !state.disabled;
            }
            ColorHandleAction::SetDisabled(disabled) => {
                state.disabled = disabled;
                if disabled {
                    state.focused = false;
                }
            }
        }
        Effect::none()
    }
}
