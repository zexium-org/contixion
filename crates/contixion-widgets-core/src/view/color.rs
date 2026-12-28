use crate::common::{Size, resolve_color_or, resolve_length_or};
use crate::tokens::{Scale, Theme, token_by_name};

/// 入力欄の 1 行の高さ。フォントサイズの 1.4 倍。
#[must_use]
pub fn line_height(size: Size, scale: Scale) -> f32 {
    font(size, scale) * 1.4
}

/// `Size` に対応するフォントサイズ。
#[must_use]
pub fn font(size: Size, scale: Scale) -> f32 {
    let (name, fallback) = match size {
        Size::S => ("font-size-75", 12.0),
        Size::M => ("font-size-100", 14.0),
        Size::L => ("font-size-200", 16.0),
        Size::XL => ("font-size-300", 18.0),
    };
    resolve_length_or(token_by_name(name), Theme::Light, scale, fallback)
}

#[must_use]
pub fn content_color(theme: Theme, scale: Scale, disabled: bool) -> [f32; 4] {
    if disabled {
        resolve_color_or(
            token_by_name("disabled-content-color"),
            theme,
            scale,
            [0.55, 0.55, 0.55, 1.0],
        )
    } else {
        resolve_color_or(
            token_by_name("neutral-content-color-default"),
            theme,
            scale,
            [0.15, 0.15, 0.15, 1.0],
        )
    }
}

#[must_use]
pub fn subdued_color(theme: Theme, scale: Scale) -> [f32; 4] {
    resolve_color_or(
        token_by_name("neutral-subdued-content-color-default"),
        theme,
        scale,
        [0.4, 0.4, 0.4, 1.0],
    )
}

#[must_use]
pub fn accent_color(theme: Theme, scale: Scale) -> [f32; 4] {
    resolve_color_or(
        token_by_name("accent-color-900"),
        theme,
        scale,
        [0.35, 0.3, 0.95, 1.0],
    )
}

/// 名前で指定したトークンの色。未解決なら中間灰。
#[must_use]
pub fn token_color(name: &str, theme: Theme, scale: Scale) -> [f32; 4] {
    resolve_color_or(token_by_name(name), theme, scale, [0.5, 0.5, 0.5, 1.0])
}

#[must_use]
pub fn gray(step: u32, theme: Theme, scale: Scale) -> [f32; 4] {
    token_color(&format!("gray-{step}"), theme, scale)
}

/// 中立色の選択面 (`neutral-background-color-selected-default`) に重ねる記号の色。
#[must_use]
pub fn inverse_color(theme: Theme, scale: Scale) -> [f32; 4] {
    token_color("icon-color-inverse", theme, scale)
}

/// ラベルと値の淡色 (`neutral-subdued-content-color-default`)。SDD の meter / progress-bar の `content-color`。
#[must_use]
pub fn subdued_content_color(theme: Theme, scale: Scale) -> [f32; 4] {
    token_color("neutral-subdued-content-color-default", theme, scale)
}

/// 見出し行と棒の間隔 (論理 px)。SDD recipe の `gap` に合わせ、s は 4、m 以上は 6。
#[must_use]
pub const fn bar_gap(size: Size) -> f32 {
    match size {
        Size::S => 4.0,
        Size::M | Size::L | Size::XL => 6.0,
    }
}

#[must_use]
pub fn white(theme: Theme, scale: Scale) -> [f32; 4] {
    resolve_color_or(token_by_name("white"), theme, scale, [1.0; 4])
}

/// 枠線で描くフォーカスリングの幅。
pub const RING_WIDTH: f32 = 2.0;
