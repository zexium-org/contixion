//! `ColorHandle` ウィジェット (SDD `color-handle` 準拠)。色の面や輪の上でつまみとなる円。
//!
//! 直径は `color-handle-size`、フォーカス時は `color-handle-size-key-focus`。縁は内側の白
//! (`color-handle-border-width`) と、外縁と内縁の黒 (`color-handle-{outer,inner}-border-*`)。
//! 影は `color-handle-drop-shadow-*` が 0 のため描かない。
//! 色は `color` (RGBA) が保持し、SDD の `color` (トークン参照) と `is_open` は使わない。`is_disabled` は `options` が保持する。

use crate::tokens::{Scale, Theme};
use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_design_data::components::{ColorHandleOptions, ColorHandlePart};

use crate::common::token_length;
use crate::view::{self, View};

#[derive(Debug, Clone, PartialEq)]
pub struct ColorHandleState {
    pub color: [f32; 4],
    options: ColorHandleOptions,
    focused: bool,
}

impl ColorHandleState {
    #[must_use]
    pub fn new(color: [f32; 4]) -> Self {
        Self {
            color,
            options: ColorHandleOptions::default(),
            focused: false,
        }
    }

    #[must_use]
    pub const fn with_color(mut self, color: [f32; 4]) -> Self {
        self.color = color;
        self
    }

    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.options.is_disabled = disabled;
        if disabled {
            self.focused = false;
        }
        self
    }

    #[must_use]
    pub const fn with_fill(mut self, fill: bool) -> Self {
        self.options.has_fill = fill;
        self
    }

    #[must_use]
    pub const fn options(&self) -> &ColorHandleOptions {
        &self.options
    }

    #[must_use]
    pub const fn is_focused(&self) -> bool {
        self.focused
    }

    #[must_use]
    pub const fn is_disabled(&self) -> bool {
        self.options.is_disabled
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
        let fill = if self.options.is_disabled {
            view::token_color("disabled-background-color", theme, scale)
        } else if self.options.has_fill {
            self.color
        } else {
            view::CLEAR
        };
        View::boxed()
            .size(size, size)
            .radius(size / 2.0)
            .fill(fill)
            .target(ColorHandlePart::Container as u32)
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

contixion_widgets_core::impl_interactive!(ColorHandleState, ColorHandle, ColorHandleAction {
    set_focused => SetFocused,
});

impl Reducer for ColorHandle {
    type State = ColorHandleState;
    type Action = ColorHandleAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            ColorHandleAction::SetColor(color) => state.color = color,
            ColorHandleAction::SetFocused(focused) => {
                state.focused = focused && !state.options.is_disabled;
            }
            ColorHandleAction::SetDisabled(disabled) => {
                state.options.is_disabled = disabled;
                if disabled {
                    state.focused = false;
                }
            }
        }
        Effect::none()
    }
}
