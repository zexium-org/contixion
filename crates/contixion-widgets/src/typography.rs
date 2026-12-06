//! Typography 部品 (`heading`・`body`・`title`・`code`) の共通部。
//!
//! 文字の大きさは `font-size-{scaleIndex}`、上下の余白は文字の大きさに対する比 (SDD の `margin`)。
//! 行の高さと字体は `TextRun` が持たないため反映しない。

use crate::common::{Size, token_length};
use crate::tokens::Scale;
use crate::view::{self, View};

/// SDD の `font-weight` 値 (`regular`・`medium`・`bold`・`extra-bold`・`black`)。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Weight {
    Regular,
    Medium,
    Bold,
    ExtraBold,
    Black,
}

impl Weight {
    pub(crate) const fn value(self) -> f32 {
        match self {
            Self::Regular => 400.0,
            Self::Medium => 500.0,
            Self::Bold => 700.0,
            Self::ExtraBold => 800.0,
            Self::Black => 900.0,
        }
    }
}

/// 文字の組の指定。`margin` は (上, 下) で、文字の大きさに対する比。
#[derive(Debug, Clone, Copy)]
pub struct Style {
    pub font_index: u16,
    pub weight: Weight,
    pub color: [f32; 4],
    pub margin: (f32, f32),
}

/// `font-size-{index}` の長さ。未解決は本文の既定の大きさ。
pub fn font_size(index: u16, scale: Scale) -> f32 {
    token_length(
        &format!("font-size-{index}"),
        scale,
        view::font(Size::M, scale),
    )
}

/// 1 つの文字の組。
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
}
