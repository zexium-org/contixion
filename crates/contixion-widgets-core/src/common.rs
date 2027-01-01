use crate::tokens::{Scale, Theme, TokenName, TokenValue, resolve, token_by_name};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Size {
    S,
    #[default]
    M,
    L,
    XL,
}

impl Size {
    #[must_use]
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::S => "s",
            Self::M => "m",
            Self::L => "l",
            Self::XL => "xl",
        }
    }
}

impl Size {
    #[must_use]
    pub fn pick<T>(self, [s, m, l, xl]: [T; 4]) -> T {
        match self {
            Self::S => s,
            Self::M => m,
            Self::L => l,
            Self::XL => xl,
        }
    }
}

#[must_use]
pub fn color_to_rgba(val: TokenValue) -> [f32; 4] {
    match val {
        TokenValue::Color(r, g, b, a) => [
            f32::from(r) / 255.0,
            f32::from(g) / 255.0,
            f32::from(b) / 255.0,
            f32::from(a) / 255.0,
        ],
        _ => [0.0, 0.0, 0.0, 1.0],
    }
}

#[must_use]
pub fn resolve_color_or(
    name: Option<TokenName>,
    theme: Theme,
    scale: Scale,
    fallback: [f32; 4],
) -> [f32; 4] {
    name.and_then(|tn| resolve(tn, theme, scale))
        .map_or(fallback, color_to_rgba)
}

#[must_use]
pub fn resolve_length_or(
    name: Option<TokenName>,
    theme: Theme,
    scale: Scale,
    fallback: f32,
) -> f32 {
    name.and_then(|tn| resolve(tn, theme, scale))
        .and_then(|tv| match tv {
            TokenValue::Length(v) | TokenValue::Number(v) => Some(v),
            _ => None,
        })
        .unwrap_or(fallback)
}

#[must_use]
pub fn length_of(token: TokenName, scale: Scale) -> f32 {
    resolve_length_or(Some(token), Theme::Light, scale, 0.0)
}

#[must_use]
pub fn color_of(token: TokenName, theme: Theme, scale: Scale) -> [f32; 4] {
    resolve_color_or(Some(token), theme, scale, [0.0; 4])
}

#[must_use]
pub fn token_length(name: &str, scale: Scale, fallback: f32) -> f32 {
    resolve_length_or(token_by_name(name), Theme::Light, scale, fallback)
}
