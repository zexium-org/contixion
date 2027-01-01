use crate::common::{Size, resolve_color_or, resolve_length_or};
use crate::num::usize_f32;
use crate::tokens::{Scale, Theme, token_by_name};

use super::color::{RING_WIDTH, content_color, font, gray, subdued_color, token_color};
use super::types::{CLEAR, View};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Interaction {
    pub hovered: bool,
    pub focused: bool,
    pub active: bool,
}

impl Interaction {
    #[must_use]
    pub fn at(
        index: usize,
        (hovered, focused, active): (Option<usize>, Option<usize>, Option<usize>),
    ) -> Self {
        let this = Some(index);
        Self {
            hovered: hovered == this,
            focused: focused == this,
            active: active == this,
        }
    }

    /// Text nodes take unspecified (`AUTO`) sizes from `measure`.
    #[must_use]
    pub const fn when(self, enabled: bool) -> Self {
        if enabled {
            self
        } else {
            Self {
                hovered: false,
                focused: false,
                active: false,
            }
        }
    }

    #[must_use]
    pub fn content_color(self, theme: Theme, scale: Scale, disabled: bool) -> [f32; 4] {
        let name = if disabled {
            "disabled-content-color"
        } else if self.active {
            "neutral-content-color-down"
        } else if self.focused {
            "neutral-content-color-key-focus"
        } else if self.hovered {
            "neutral-content-color-hover"
        } else {
            "neutral-content-color-default"
        };
        token_color(name, theme, scale)
    }

    #[must_use]
    pub fn ring_color(self, theme: Theme, scale: Scale) -> [f32; 4] {
        if self.focused {
            token_color("focus-indicator-color", theme, scale)
        } else {
            CLEAR
        }
    }

    #[must_use]
    pub fn row_fill(self, selected: bool, theme: Theme, scale: Scale) -> [f32; 4] {
        match (self.active, selected, self.hovered) {
            (true, _, _) | (_, true, true) => gray(300, theme, scale),
            (_, true, false) => gray(200, theme, scale),
            (_, false, true) => gray(100, theme, scale),
            _ => CLEAR,
        }
    }
}

#[must_use]
pub fn disc(d: f32, color: [f32; 4]) -> View {
    View::boxed().size(d, d).radius(d / 2.0).fill(color)
}

#[must_use]
pub fn bar(length: f32, thickness: f32, rail: [f32; 4], fill: [f32; 4]) -> View {
    let radius = thickness / 2.0;
    View::boxed()
        .height(thickness)
        .radius(radius)
        .fill(rail)
        .with(
            View::boxed()
                .size(length, thickness)
                .radius(radius)
                .fill(fill),
        )
}

#[derive(Debug, Clone, Copy)]
pub struct SliderTrack {
    pub width: f32,
    pub height: f32,
    pub handle: f32,
    pub thickness: f32,
    pub rail: [f32; 4],
    pub accent: [f32; 4],
    pub knob: [f32; 4],
    pub hover: [f32; 4],
    pub down: [f32; 4],
    pub focus: [f32; 4],
    pub down_width: f32,
    pub gap: f32,
}

impl SliderTrack {
    #[must_use]
    pub const fn handle_x(&self, ratio: f32) -> f32 {
        ratio * (self.width - self.handle)
    }

    #[must_use]
    pub const fn center_x(&self, ratio: f32) -> f32 {
        self.handle_x(ratio) + self.handle / 2.0
    }
}

#[must_use]
pub fn slider_track(track: &SliderTrack, fill: [f32; 2], handles: &[(f32, Interaction)]) -> View {
    let SliderTrack {
        width,
        height,
        handle,
        thickness,
        rail,
        accent,
        knob,
        hover,
        down,
        focus,
        down_width,
        gap,
    } = *track;
    let groove_y = (height - thickness) / 2.0;
    let bar = |length: f32, x: f32, color: [f32; 4]| {
        View::boxed()
            .size(length, thickness)
            .at(x, groove_y)
            .radius(thickness / 2.0)
            .fill(color)
    };
    handles.iter().fold(
        View::boxed()
            .size(width, height)
            .with(bar(width, 0.0, rail))
            .with(bar(fill[1] - fill[0], fill[0], accent)),
        |view, &(ratio, state)| {
            let (border, border_color) = if state.active {
                (down_width.min(handle / 2.0), down)
            } else if state.hovered {
                (2.0, hover)
            } else {
                (2.0, accent)
            };
            let (x, y) = (track.handle_x(ratio), (height - handle) / 2.0);
            let view = view.with(disc(handle, knob).at(x, y).border(border, border_color));
            if state.focused {
                view.with(ring(handle + gap + gap, RING_WIDTH, focus).at(x - gap, y - gap))
            } else {
                view
            }
        },
    )
}

#[must_use]
pub fn ring(d: f32, thickness: f32, color: [f32; 4]) -> View {
    View::boxed()
        .size(d, d)
        .radius(d / 2.0)
        .border(thickness, color)
}

#[must_use]
pub fn on_circle(box_d: f32, radius: f32, turn: f32, dot: f32, v: View) -> View {
    let theta = turn * std::f32::consts::TAU;
    v.at(
        (radius.mul_add(theta.sin(), box_d / 2.0) - dot / 2.0).max(0.0),
        (radius.mul_add(-theta.cos(), box_d / 2.0) - dot / 2.0).max(0.0),
    )
}

#[must_use]
pub fn arc_dots(
    box_d: f32,
    radius: f32,
    dot: f32,
    from: f32,
    sweep: f32,
    count: usize,
    color: impl Fn(f32) -> [f32; 4],
) -> Vec<View> {
    (0..=count)
        .map(|i| {
            let turn = from + sweep * usize_f32(i) / usize_f32(count.max(1));
            on_circle(box_d, radius, turn, dot, disc(dot, color(turn)))
        })
        .collect()
}

#[must_use]
pub fn surface(theme: Theme, scale: Scale) -> View {
    View::column()
        .fill(resolve_color_or(
            token_by_name("background-layer-2-color"),
            theme,
            scale,
            [1.0; 4],
        ))
        .border(
            resolve_length_or(token_by_name("border-width-100"), Theme::Light, scale, 1.0),
            gray(300, theme, scale),
        )
        .radius(resolve_length_or(
            token_by_name("corner-radius-100"),
            Theme::Light,
            scale,
            8.0,
        ))
        .shadow(
            token_color("drop-shadow-elevated-color", theme, scale),
            [0.0, 2.0],
            8.0,
            0.0,
        )
}

#[derive(Debug, Clone, Copy, Default)]
pub struct FieldStyle {
    pub size: Size,
    pub height: f32,
    pub disabled: bool,
    pub invalid: bool,
    pub quiet: bool,
    pub hovered: bool,
    pub focused: bool,
    pub pill: bool,
}

#[must_use]
pub fn field(theme: Theme, scale: Scale, s: &FieldStyle) -> View {
    let (border_name, border_width) = if s.disabled {
        ("disabled-border-color", 1.0)
    } else if s.invalid {
        ("negative-border-color-default", 1.0)
    } else if s.focused {
        ("focus-indicator-color", 2.0)
    } else if s.hovered {
        ("gray-600", 1.0)
    } else {
        ("gray-500", 1.0)
    };
    let border = resolve_color_or(
        token_by_name(border_name),
        theme,
        scale,
        [0.5, 0.5, 0.5, 1.0],
    );
    let fill = if s.quiet {
        CLEAR
    } else if s.disabled {
        resolve_color_or(
            token_by_name("disabled-background-color"),
            theme,
            scale,
            [0.9, 0.9, 0.9, 1.0],
        )
    } else {
        resolve_color_or(token_by_name("gray-50"), theme, scale, [1.0; 4])
    };
    let radius = if s.pill {
        s.height / 2.0
    } else {
        resolve_length_or(token_by_name("corner-radius-100"), Theme::Light, scale, 8.0)
    };
    View::row()
        .height(s.height)
        .min_width(192.0)
        .pad_x(12.0 - border_width)
        .gap(8.0)
        .align_center()
        .fill(fill)
        .border(border_width, border)
        .radius(radius)
}

#[must_use]
pub fn field_text(
    value: &str,
    placeholder: &str,
    size: Size,
    disabled: bool,
    theme: Theme,
    scale: Scale,
) -> View {
    let fs = font(size, scale);
    if value.is_empty() {
        View::text(placeholder, fs, 400.0, subdued_color(theme, scale))
    } else {
        View::text(value, fs, 400.0, content_color(theme, scale, disabled))
    }
}

#[must_use]
pub fn focus_ring(w: f32, h: f32, radius: f32, color: [f32; 4]) -> View {
    View::boxed()
        .size(w, h)
        .at(0.0, 0.0)
        .radius(radius)
        .border(2.0, color)
}
