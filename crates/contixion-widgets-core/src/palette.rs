//! ホスト画面の面と文字の配色。トークンは `TokenName` の列挙で指定する。

use crate::common::resolve_color_or;
use crate::tokens::{Scale, Theme, TokenName};

const UNRESOLVED: [f32; 4] = [0.5, 0.5, 0.5, 1.0];

/// ホスト画面の面 (背景・見出し・カード) と文字の色。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Palette {
    pub bg: [f32; 4],
    pub bar_bg: [f32; 4],
    pub card_bg: [f32; 4],
    pub card_border: [f32; 4],
    pub text: [f32; 4],
    pub sub: [f32; 4],
}

impl Theme {
    #[must_use]
    pub fn palette(self, scale: Scale) -> Palette {
        let color = |token| resolve_color_or(Some(token), self, scale, UNRESOLVED);
        Palette {
            bg: color(TokenName::BackgroundLayer1Color),
            bar_bg: color(TokenName::BackgroundBaseColor),
            card_bg: color(TokenName::BackgroundLayer2Color),
            card_border: color(TokenName::Gray300),
            text: color(TokenName::NeutralContentColorDefault),
            sub: color(TokenName::NeutralSubduedContentColorDefault),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_role_resolves_to_a_token_value() {
        for theme in [Theme::Light, Theme::Dark] {
            let palette = theme.palette(Scale::Desktop);
            for color in [
                palette.bg,
                palette.bar_bg,
                palette.card_bg,
                palette.card_border,
                palette.text,
                palette.sub,
            ] {
                assert_ne!(color, UNRESOLVED);
            }
        }
    }

    #[test]
    fn themes_differ() {
        assert_ne!(
            Theme::Light.palette(Scale::Desktop),
            Theme::Dark.palette(Scale::Desktop)
        );
    }
}
