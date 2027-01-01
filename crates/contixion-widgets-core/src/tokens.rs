//! Tokens used by widgets, bound by legacy name; all declared in one `declare_tokens!`.

use std::collections::HashMap;
use std::sync::{OnceLock, PoisonError, RwLock};

use contixion_design_data::{
    ColorScheme, Contrast, ModeContext, TokenId, token_by_name as sdd_token_by_name,
};
pub use contixion_design_data::{Scale, TokenValue};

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

#[must_use]
pub fn token_by_name(name: &str) -> Option<TokenName> {
    binding().by_name.get(name).copied()
}

static ACCENT_SEED: RwLock<Option<[f32; 4]>> = RwLock::new(None);

/// `seed` is RGBA, clamped; `None` restores SDD values. Global, affects all later `resolve` calls.
pub fn set_accent_seed(seed: Option<[f32; 4]>) {
    *ACCENT_SEED.write().unwrap_or_else(PoisonError::into_inner) = seed;
}

fn accent_seed() -> Option<[f32; 4]> {
    *ACCENT_SEED.read().unwrap_or_else(PoisonError::into_inner)
}

fn accent_override(token: TokenName, theme: Theme, seed: [f32; 4]) -> Option<TokenValue> {
    let toward = |amount: f32| match theme {
        Theme::Light => -amount,
        Theme::Dark => amount,
    };
    let adjust = match token {
        TokenName::AccentBackgroundColorDefault
        | TokenName::AccentBackgroundColorKeyFocus
        | TokenName::AccentVisualColor => 0.0,
        TokenName::AccentBackgroundColorHover => toward(0.10),
        TokenName::AccentBackgroundColorDown => toward(0.20),
        TokenName::AccentContentColorDefault | TokenName::AccentContentColorKeyFocus => {
            toward(0.15)
        }
        TokenName::AccentContentColorHover => toward(0.25),
        TokenName::AccentContentColorDown => toward(0.35),
        TokenName::AccentColor900 => -0.45,
        _ => return None,
    };
    let channel = |value: f32| {
        let value = value.clamp(0.0, 1.0);
        let adjusted = if adjust < 0.0 {
            value * (1.0 + adjust)
        } else {
            value + (1.0 - value) * adjust
        };
        (adjusted * 255.0).round() as u8
    };
    Some(TokenValue::Color(
        channel(seed[0]),
        channel(seed[1]),
        channel(seed[2]),
        (seed[3].clamp(0.0, 1.0) * 255.0).round() as u8,
    ))
}

#[must_use]
pub fn resolve(token: TokenName, theme: Theme, scale: Scale) -> Option<TokenValue> {
    if let Some(seed) = accent_seed()
        && let Some(value) = accent_override(token, theme, seed)
    {
        return Some(value);
    }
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
    fn accent_seed_overrides_accent_tokens_only() {
        // The seed is global, so clear it even on failure.
        struct ClearOnDrop;
        impl Drop for ClearOnDrop {
            fn drop(&mut self) {
                set_accent_seed(None);
            }
        }
        let _clear = ClearOnDrop;

        let accent = [
            TokenName::AccentBackgroundColorDefault,
            TokenName::AccentBackgroundColorHover,
            TokenName::AccentBackgroundColorDown,
            TokenName::AccentBackgroundColorKeyFocus,
            TokenName::AccentContentColorDefault,
            TokenName::AccentContentColorHover,
            TokenName::AccentContentColorDown,
            TokenName::AccentContentColorKeyFocus,
            TokenName::AccentVisualColor,
            TokenName::AccentColor900,
        ];
        let sdd: Vec<_> = accent
            .iter()
            .map(|&token| resolve(token, Theme::Light, Scale::Desktop))
            .collect();
        let gray = resolve(TokenName::Gray100, Theme::Light, Scale::Desktop);

        set_accent_seed(Some([0.2, 0.4, 0.6, 1.0]));
        let seed = Some(TokenValue::Color(51, 102, 153, 255));
        for token in [
            TokenName::AccentBackgroundColorDefault,
            TokenName::AccentBackgroundColorKeyFocus,
            TokenName::AccentVisualColor,
        ] {
            for theme in [Theme::Light, Theme::Dark] {
                assert_eq!(resolve(token, theme, Scale::Desktop), seed, "{token:?}");
            }
        }
        assert_eq!(
            resolve(
                TokenName::AccentBackgroundColorHover,
                Theme::Light,
                Scale::Desktop
            ),
            Some(TokenValue::Color(46, 92, 138, 255))
        );
        assert_eq!(
            resolve(
                TokenName::AccentBackgroundColorDown,
                Theme::Light,
                Scale::Desktop
            ),
            Some(TokenValue::Color(41, 82, 122, 255))
        );
        assert_eq!(
            resolve(
                TokenName::AccentBackgroundColorHover,
                Theme::Dark,
                Scale::Desktop
            ),
            Some(TokenValue::Color(71, 117, 163, 255))
        );
        assert_eq!(
            resolve(
                TokenName::AccentContentColorDefault,
                Theme::Light,
                Scale::Desktop
            ),
            Some(TokenValue::Color(43, 87, 130, 255))
        );
        assert_eq!(
            resolve(
                TokenName::AccentContentColorDefault,
                Theme::Dark,
                Scale::Desktop
            ),
            Some(TokenValue::Color(82, 125, 168, 255))
        );
        assert_eq!(
            resolve(TokenName::AccentColor900, Theme::Dark, Scale::Desktop),
            Some(TokenValue::Color(28, 56, 84, 255))
        );
        for &token in &accent {
            assert!(matches!(
                resolve(token, Theme::Light, Scale::Desktop),
                Some(TokenValue::Color(..))
            ));
        }
        assert_eq!(
            resolve(TokenName::Gray100, Theme::Light, Scale::Desktop),
            gray
        );
        assert_eq!(
            resolve(TokenName::ComponentHeight100, Theme::Light, Scale::Desktop),
            Some(TokenValue::Length(32.0))
        );

        set_accent_seed(None);
        for (&token, expected) in accent.iter().zip(&sdd) {
            assert_eq!(
                resolve(token, Theme::Light, Scale::Desktop),
                *expected,
                "{token:?}"
            );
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
