//! Spectrum Design Data (SDD) のトークン。
//!
//! `build.rs` が `data/` を cascade 解決し、トークンごと・モード文脈ごとの値を静的配列へ生成する。
//! トークンは `uuid` または `legacyKey` で引く。

mod generated {
    use crate::TokenValue;

    include!(concat!(env!("OUT_DIR"), "/design_data.rs"));
}

/// 解決済みのトークン値。複合値 (オブジェクト、配列) は `None` として扱う。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TokenValue {
    Color(u8, u8, u8, u8),
    Length(f32),
    Number(f32),
    Text(&'static str),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ColorScheme {
    Light,
    Dark,
    Wireframe,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Scale {
    Desktop,
    Mobile,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Contrast {
    Regular,
    High,
}

/// 3 つのモードセットの組。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ModeContext {
    pub color_scheme: ColorScheme,
    pub scale: Scale,
    pub contrast: Contrast,
}

impl ModeContext {
    const SCALES: usize = 2;
    const CONTRASTS: usize = 2;
    /// 文脈の総数。生成コードの `CONTEXT_COUNT` と一致する (下の `const` 検査)。
    pub const COUNT: usize = 3 * Self::SCALES * Self::CONTRASTS;

    const fn index(self) -> usize {
        (self.color_scheme as usize * Self::SCALES + self.scale as usize) * Self::CONTRASTS
            + self.contrast as usize
    }
}

const _: () = assert!(ModeContext::COUNT == generated::CONTEXT_COUNT);

/// トークンの識別子。同じ conceptId または `legacyKey` を持つ行 (モード別の行) が 1 つの識別子になる。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TokenId(u32);

impl TokenId {
    #[must_use]
    pub const fn index(self) -> usize {
        self.0 as usize
    }
}

#[must_use]
pub const fn token_count() -> usize {
    generated::TOKEN_COUNT
}

/// 全トークンの識別子を昇順に返す。
pub fn all_tokens() -> impl Iterator<Item = TokenId> {
    (0..generated::TOKEN_COUNT).filter_map(|index| u32::try_from(index).ok().map(TokenId))
}

fn lookup(table: &[(&str, u32)], key: &str) -> Option<TokenId> {
    table
        .binary_search_by_key(&key, |&(name, _)| name)
        .ok()
        .and_then(|position| table.get(position))
        .map(|&(_, id)| TokenId(id))
}

/// 行の `uuid` からトークンを引く。
#[must_use]
pub fn token_by_uuid(uuid: &str) -> Option<TokenId> {
    lookup(&generated::UUIDS, uuid)
}

/// `legacyKey` (旧 `@adobe/spectrum-tokens` の名前) からトークンを引く。
#[must_use]
pub fn token_by_legacy_key(key: &str) -> Option<TokenId> {
    lookup(&generated::LEGACY_KEYS, key)
}

/// 文脈での値。複合値と未解決は `None`。
#[must_use]
pub fn resolve(token: TokenId, context: ModeContext) -> Option<TokenValue> {
    generated::VALUES
        .get(token.index())?
        .get(context.index())
        .copied()
        .flatten()
}

#[cfg(test)]
mod tests {
    use super::*;

    const LIGHT_DESKTOP: ModeContext = ModeContext {
        color_scheme: ColorScheme::Light,
        scale: Scale::Desktop,
        contrast: Contrast::Regular,
    };

    #[test]
    fn tokens_exist() {
        assert!(token_count() > 0);
        assert_eq!(all_tokens().count(), token_count());
    }

    #[test]
    fn legacy_key_round_trips_through_uuid_table() {
        let id = token_by_legacy_key("checkbox-control-size-medium");
        assert!(id.is_some());
        assert_eq!(
            resolve(id.unwrap_or(TokenId(0)), LIGHT_DESKTOP),
            Some(TokenValue::Length(16.0))
        );
    }

    #[test]
    fn unknown_keys_are_absent() {
        assert_eq!(token_by_legacy_key("no-such-token"), None);
        assert_eq!(token_by_uuid("no-such-uuid"), None);
    }

    #[test]
    fn context_indices_are_unique() {
        let mut seen = [false; ModeContext::COUNT];
        for color_scheme in [
            ColorScheme::Light,
            ColorScheme::Dark,
            ColorScheme::Wireframe,
        ] {
            for scale in [Scale::Desktop, Scale::Mobile] {
                for contrast in [Contrast::Regular, Contrast::High] {
                    let index = ModeContext {
                        color_scheme,
                        scale,
                        contrast,
                    }
                    .index();
                    let first_visit = seen
                        .get_mut(index)
                        .is_some_and(|flag| !std::mem::replace(flag, true));
                    assert!(first_visit);
                }
            }
        }
        assert!(seen.iter().all(|&s| s));
    }
}
