//! Typography 部品 (`heading`・`body`・`title`・`code`・`detail`) の共通部。
//!
//! 文字の大きさは `font-size-{scaleIndex}`、上下の余白は文字の大きさに対する比 (SDD の `margin`)。
//! 字体は `TextRun` が持たないため反映しない。
//!
//! `script` (`latin`・`cjk`) の効果は SDD relationships の `script: cjk` 行に従う。
//! 多くの部品で `cjk` は文字の大きさが一段小さく、行の高さが広い (`cjk-line-height-*`)。
//! 大きさの段の対応は部品ごとに違うため、各部品の `font_index` が持つ。ここでは行の高さと、
//! 未宣言トークン (`font-size-25`・`font-size-800` など `tokens.rs` に無い添字) の
//! フォールバック値だけを持つ。フォールバックは SDD の desktop 値で、mobile ではずれる。

use crate::common::token_length;
use crate::tokens::Scale;
use crate::view::View;

/// SDD の option `script`。部品ごとの生成型 (`BodyScript` など) から変換して使う。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Script {
    #[default]
    Latin,
    Cjk,
}

impl Script {
    #[must_use]
    pub const fn is_cjk(self) -> bool {
        matches!(self, Self::Cjk)
    }
}

/// SDD の `font-weight` 値 (`light`・`regular`・`medium`・`bold`・`extra-bold`・`black`)。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Weight {
    Light,
    Regular,
    Medium,
    Bold,
    ExtraBold,
    Black,
}

impl Weight {
    pub(crate) const fn value(self) -> f32 {
        match self {
            Self::Light => 300.0,
            Self::Regular => 400.0,
            Self::Medium => 500.0,
            Self::Bold => 700.0,
            Self::ExtraBold => 800.0,
            Self::Black => 900.0,
        }
    }
}

/// 文字の組の指定。`margin` は (上, 下) で、文字の大きさに対する比。
/// `font_index` は `script` 適用後の `font-size-*` の添字。
#[derive(Debug, Clone, Copy)]
pub struct Style {
    pub font_index: u16,
    pub weight: Weight,
    pub color: [f32; 4],
    pub margin: (f32, f32),
}

/// `font-size-{index}` の desktop 値。トークンが未宣言の添字のフォールバック。
const fn font_size_fallback(index: u16) -> f32 {
    match index {
        25 => 10.0,
        50 => 11.0,
        75 => 12.0,
        100 => 14.0,
        200 => 16.0,
        300 => 18.0,
        400 => 20.0,
        500 => 22.0,
        600 => 25.0,
        700 => 28.0,
        800 => 32.0,
        900 => 36.0,
        1000 => 40.0,
        1100 => 45.0,
        1200 => 51.0,
        1300 => 58.0,
        1400 => 65.0,
        1500 => 73.0,
        _ => 14.0,
    }
}

/// `font-size-{index}` の長さ。未宣言の添字は SDD の desktop 値。
pub fn font_size(index: u16, scale: Scale) -> f32 {
    token_length(
        &format!("font-size-{index}"),
        scale,
        font_size_fallback(index),
    )
}

/// 行の高さの倍率。`index` は 100 か 200 で、`cjk` は `cjk-line-height-{index}`。
/// `cjk-line-height-*` は未宣言トークンのため、SDD の値 (100: 1.5、200: 1.7) が効く。
pub fn line_height(script: Script, index: u16, scale: Scale) -> f32 {
    let (name, fallback) = match (script.is_cjk(), index) {
        (false, 100) => ("line-height-100", 1.3),
        (true, 100) => ("cjk-line-height-100", 1.5),
        (false, _) => ("line-height-200", 1.5),
        (true, _) => ("cjk-line-height-200", 1.7),
    };
    token_length(name, scale, fallback)
}

/// 1 つの文字の組。行の高さは呼び出し側が `line_height` で付ける。
pub fn run(text: &str, style: &Style, scale: Scale) -> View {
    let size = font_size(style.font_index, scale);
    let (top, bottom) = style.margin;
    View::text(text, size, style.weight.value(), style.color).margin(
        0.0,
        size * top,
        0.0,
        size * bottom,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn weights_increase() {
        let values = [
            Weight::Light,
            Weight::Regular,
            Weight::Medium,
            Weight::Bold,
            Weight::ExtraBold,
            Weight::Black,
        ]
        .map(Weight::value);
        assert!(values.is_sorted_by(|lower, upper| lower < upper));
    }

    #[test]
    fn larger_index_gives_larger_font() {
        assert!(font_size(500, Scale::Desktop) > font_size(100, Scale::Desktop));
    }

    #[test]
    fn undeclared_index_uses_sdd_desktop_value() {
        // `font-size-25`・`font-size-800` は未宣言。cjk の段で使う。
        assert!((font_size(25, Scale::Desktop) - 10.0).abs() < 0.01);
        assert!((font_size(800, Scale::Desktop) - 32.0).abs() < 0.01);
        assert!(font_size(800, Scale::Desktop) < font_size(900, Scale::Desktop));
    }

    #[test]
    fn cjk_line_height_is_wider() {
        for index in [100, 200] {
            assert!(
                line_height(Script::Cjk, index, Scale::Desktop)
                    > line_height(Script::Latin, index, Scale::Desktop)
            );
        }
    }
}
