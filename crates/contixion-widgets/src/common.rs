//! contixion-widgets: 共通型とヘルパー。

use crate::tokens::{Scale, Theme, TokenName, TokenValue, resolve, token_by_name};

/// ウィジェットのサイズ。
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
    /// 段階に対応する値を選ぶ。引数は `[S, M, L, XL]` の順。
    pub(crate) fn pick<T>(self, [s, m, l, xl]: [T; 4]) -> T {
        match self {
            Self::S => s,
            Self::M => m,
            Self::L => l,
            Self::XL => xl,
        }
    }
}

/// `Size` と、生成された 4 段階 (`S`, `M`, `L`, `Xl`) の size 列挙体の相互変換を実装する。
macro_rules! impl_size_conversions {
    ($generated:ident) => {
        impl From<$crate::common::Size> for $generated {
            fn from(size: $crate::common::Size) -> Self {
                match size {
                    $crate::common::Size::S => Self::S,
                    $crate::common::Size::M => Self::M,
                    $crate::common::Size::L => Self::L,
                    $crate::common::Size::XL => Self::Xl,
                }
            }
        }

        impl From<$generated> for $crate::common::Size {
            fn from(size: $generated) -> Self {
                match size {
                    $generated::S => Self::S,
                    $generated::M => Self::M,
                    $generated::L => Self::L,
                    $generated::Xl => Self::XL,
                }
            }
        }
    };
}
pub(crate) use impl_size_conversions;

/// `TokenValue::Color` を RGBA `[f32; 4]` (0.0..=1.0) に変換する。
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

/// トークンを解決して RGBA `[f32; 4]` を返す。未解決時はフォールバックを返す。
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

/// トークンを解決して長さを返す。未解決時はフォールバックを返す。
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

/// 名前で指定したトークンを長さとして解決する。未解決または長さでない値はフォールバックを返す。
#[must_use]
pub fn token_length(name: &str, scale: Scale, fallback: f32) -> f32 {
    resolve_length_or(token_by_name(name), Theme::Light, scale, fallback)
}
