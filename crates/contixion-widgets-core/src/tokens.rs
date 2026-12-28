//! ウィジェットが参照するトークン。
//!
//! 値の出典は Spectrum Design Data (`contixion-design-data`)。名前は旧名 (`legacyKey`、または構造化名から導く
//! 同形式のキー。`contixion_design_data::token_by_name`) で束縛する。宣言は `declare_tokens!` の 1 箇所に集約する。

use std::collections::HashMap;
use std::sync::OnceLock;

use contixion_design_data::{
    ColorScheme, Contrast, ModeContext, TokenId, token_by_name as sdd_token_by_name,
};
pub use contixion_design_data::{Scale, TokenValue};

/// 配色。SDD の `colorScheme` のうちウィジェットが選ぶ 2 種。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Theme {
    Light,
    Dark,
}

impl Theme {
    const fn color_scheme(self) -> ColorScheme {
        match self {
            Self::Light => ColorScheme::Light,
            Self::Dark => ColorScheme::Dark,
        }
    }
}

mod names;

pub use names::TokenName;

/// 宣言したトークンの SDD 上の識別子と、名前からの逆引き。初回の参照で構築する。
struct Binding {
    ids: Vec<Option<TokenId>>,
    by_name: HashMap<&'static str, TokenName>,
}

fn binding() -> &'static Binding {
    static BINDING: OnceLock<Binding> = OnceLock::new();
    BINDING.get_or_init(|| Binding {
        ids: TokenName::ALL
            .iter()
            .map(|token| sdd_token_by_name(token.name()))
            .collect(),
        by_name: TokenName::ALL
            .iter()
            .map(|&token| (token.name(), token))
            .collect(),
    })
}

/// SDD 上の名前から宣言済みのトークンを引く。未宣言の名前は `None`。
#[must_use]
pub fn token_by_name(name: &str) -> Option<TokenName> {
    binding().by_name.get(name).copied()
}

/// 配色とスケールでの値。複合値と未解決は `None`。コントラストは常に `regular`。
#[must_use]
pub fn resolve(token: TokenName, theme: Theme, scale: Scale) -> Option<TokenValue> {
    let id = binding().ids.get(token as usize).copied().flatten()?;
    contixion_design_data::resolve(
        id,
        ModeContext {
            color_scheme: theme.color_scheme(),
            scale,
            contrast: Contrast::Regular,
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn declared_names_are_unique() {
        assert_eq!(binding().by_name.len(), TokenName::ALL.len());
    }

    #[test]
    fn every_declared_name_binds_to_an_sdd_token() {
        let unbound: Vec<&str> = TokenName::ALL
            .iter()
            .zip(&binding().ids)
            .filter(|(_, id)| id.is_none())
            .map(|(token, _)| token.name())
            .collect();
        assert!(unbound.is_empty(), "{unbound:?}");
    }

    #[test]
    fn lookup_round_trips() {
        for &token in TokenName::ALL {
            assert_eq!(token_by_name(token.name()), Some(token));
        }
        assert_eq!(token_by_name("no-such-token"), None);
    }

    #[test]
    fn cjk_typography_tokens_follow_scale() {
        // SDD の desktop / mobile 値。`cjk` の段で使う添字と行の高さ。
        let lengths = [
            (TokenName::FontSize25, 10.0, 12.0),
            (TokenName::FontSize800, 32.0, 39.0),
            (TokenName::FontSize1000, 40.0, 49.0),
            (TokenName::FontSize1200, 51.0, 62.0),
            (TokenName::FontSize1400, 65.0, 79.0),
            (
                TokenName::IllustratedMessageSmallCjkTitleFontSize,
                14.0,
                15.0,
            ),
            (
                TokenName::IllustratedMessageMediumCjkTitleFontSize,
                18.0,
                19.0,
            ),
            (
                TokenName::IllustratedMessageLargeCjkTitleFontSize,
                20.0,
                22.0,
            ),
        ];
        for (token, desktop, mobile) in lengths {
            assert_eq!(
                resolve(token, Theme::Light, Scale::Desktop),
                Some(TokenValue::Length(desktop)),
                "{token:?}"
            );
            assert_eq!(
                resolve(token, Theme::Light, Scale::Mobile),
                Some(TokenValue::Length(mobile)),
                "{token:?}"
            );
        }
        for (token, value) in [
            (TokenName::CjkLineHeight100, 1.5),
            (TokenName::CjkLineHeight200, 1.7),
        ] {
            for scale in [Scale::Desktop, Scale::Mobile] {
                assert_eq!(
                    resolve(token, Theme::Light, scale),
                    Some(TokenValue::Number(value)),
                    "{token:?}"
                );
            }
        }
        for token in [TokenName::DetailColor, TokenName::TitleColor] {
            let light = resolve(token, Theme::Light, Scale::Desktop);
            let dark = resolve(token, Theme::Dark, Scale::Desktop);
            assert!(matches!(light, Some(TokenValue::Color(..))), "{token:?}");
            assert_ne!(light, dark, "{token:?}");
        }
    }

    #[test]
    fn values_follow_scale_and_theme() {
        assert_eq!(
            resolve(TokenName::ComponentHeight100, Theme::Light, Scale::Desktop),
            Some(TokenValue::Length(32.0))
        );
        assert_eq!(
            resolve(TokenName::ComponentHeight100, Theme::Light, Scale::Mobile),
            Some(TokenValue::Length(40.0))
        );
        let light = resolve(TokenName::Gray100, Theme::Light, Scale::Desktop);
        let dark = resolve(TokenName::Gray100, Theme::Dark, Scale::Desktop);
        assert!(matches!(light, Some(TokenValue::Color(..))));
        assert_ne!(light, dark);
    }
}
