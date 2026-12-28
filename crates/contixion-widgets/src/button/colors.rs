use super::*;
use crate::tokens::{Scale, Theme};
use crate::view::gray;

impl ButtonState {
    #[must_use]
    pub fn background_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        self.blend_color(|state, flags| state.background_color_for(flags, theme, scale))
    }

    pub(super) fn background_color_for(
        &self,
        (hovered, focused, active): InteractionFlags,
        theme: Theme,
        scale: Scale,
    ) -> [f32; 4] {
        if self.is_outline() {
            return [0.0, 0.0, 0.0, 0.0];
        }

        if self.options.is_disabled {
            return resolve_color_or(
                token_by_name("gray-100"),
                theme,
                scale,
                [0.9, 0.9, 0.9, 1.0],
            );
        }

        let token_str = match self.options.variant {
            ButtonVariant::Accent => {
                if active {
                    "accent-background-color-down"
                } else if focused {
                    "accent-background-color-key-focus"
                } else if hovered {
                    "accent-background-color-hover"
                } else {
                    "accent-background-color-default"
                }
            }
            ButtonVariant::Negative => {
                if active {
                    "negative-background-color-down"
                } else if focused {
                    "negative-background-color-key-focus"
                } else if hovered {
                    "negative-background-color-hover"
                } else {
                    "negative-background-color-default"
                }
            }
            ButtonVariant::Primary | ButtonVariant::Secondary => {
                if active {
                    "neutral-background-color-down"
                } else if focused {
                    "neutral-background-color-key-focus"
                } else if hovered {
                    "neutral-background-color-hover"
                } else {
                    "neutral-background-color-default"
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
    pub fn border_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        self.blend_color(|state, flags| state.border_color_for(flags, theme, scale))
    }

    pub(super) fn border_color_for(
        &self,
        (hovered, focused, active): InteractionFlags,
        theme: Theme,
        scale: Scale,
    ) -> [f32; 4] {
        if !self.is_outline() {
            return [0.0, 0.0, 0.0, 0.0];
        }

        if self.options.is_disabled {
            return resolve_color_or(
                token_by_name("gray-200"),
                theme,
                scale,
                [0.8, 0.8, 0.8, 1.0],
            );
        }

        let token_str = if active || focused || hovered {
            "gray-800"
        } else {
            "gray-300"
        };

        resolve_color_or(token_by_name(token_str), theme, scale, [0.5, 0.5, 0.5, 1.0])
    }

    #[must_use]
    pub fn content_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        self.blend_color(|state, flags| state.content_color_for(flags, theme, scale))
    }

    pub(super) fn content_color_for(
        &self,
        (hovered, focused, active): InteractionFlags,
        theme: Theme,
        scale: Scale,
    ) -> [f32; 4] {
        if self.options.is_disabled {
            return resolve_color_or(
                token_by_name("disabled-content-color"),
                theme,
                scale,
                [0.6, 0.6, 0.6, 1.0],
            );
        }

        if self.is_outline() {
            let token_str = if active {
                "neutral-content-color-down"
            } else if focused {
                "neutral-content-color-key-focus"
            } else if hovered {
                "neutral-content-color-hover"
            } else {
                "neutral-content-color-default"
            };
            return resolve_color_or(token_by_name(token_str), theme, scale, [0.1, 0.1, 0.1, 1.0]);
        }

        match self.options.variant {
            ButtonVariant::Accent | ButtonVariant::Negative => {
                resolve_color_or(token_by_name("white"), theme, scale, [1.0, 1.0, 1.0, 1.0])
            }
            ButtonVariant::Primary | ButtonVariant::Secondary => gray(25, theme, scale),
        }
    }
}
