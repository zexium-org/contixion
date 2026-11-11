//! contixion-conformance: 仕様表の読み込みと検証。
//!
//! `spec/<component>.toml` を読み込み、表駆動テストを実行する。
//! P0 時点では §3 の「寸法」テストのみ実装。

use contixion_tokens::{Scale, Theme, TokenName, TokenValue, resolve, token_by_name};
use serde::Deserialize;
use std::fmt;
use std::fs;
use std::path::Path;

// ---------------------------------------------------------------------------
// Spec 構造体
// ---------------------------------------------------------------------------

/// 1 コンポーネントの仕様表全体。
#[derive(Debug, Deserialize)]
pub struct Spec {
    pub meta: Meta,
    #[serde(default)]
    pub dimensions: Vec<DimensionTest>,
}

#[derive(Debug, Deserialize)]
pub struct Meta {
    pub component: String,
    pub source_url: String,
    pub swc_version: String,
    pub tokens_version: String,
}

/// 寸法テスト 1 行。
///
/// TOML 上では `value`（不変値）か `value_desktop`/`value_mobile` の
/// いずれかで期待値を指定する。
#[derive(Debug, Deserialize)]
pub struct DimensionTest {
    pub size: String,
    pub property: String,
    pub token: String,
    /// 不変の場合の期待値
    #[serde(default)]
    pub value: Option<String>,
    /// Desktop 期待値
    #[serde(default)]
    pub value_desktop: Option<String>,
    /// Mobile 期待値
    #[serde(default)]
    pub value_mobile: Option<String>,
}

impl DimensionTest {
    fn value_for(&self, scale: Scale) -> Option<&str> {
        let v = match scale {
            Scale::Desktop => self.value_desktop.as_deref(),
            Scale::Mobile => self.value_mobile.as_deref(),
        };
        v.or_else(|| self.value.as_deref())
    }
}

// ---------------------------------------------------------------------------
// テスト失敗の表現
// ---------------------------------------------------------------------------

/// 1 件の寸法テスト失敗。
#[derive(Debug)]
pub struct DimensionFailure {
    pub size: String,
    pub property: String,
    pub token: String,
    pub scale: Scale,
    pub expected: String,
    pub actual: Option<TokenValue>,
}

impl fmt::Display for DimensionFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let tag = if self.actual.is_some() {
            "MISMATCH"
        } else {
            "UNKNOWN TOKEN"
        };
        write!(
            f,
            "[{tag}] size={} property={} token=\"{}\" scale={:?}: expected \"{}\", got ",
            self.size, self.property, self.token, self.scale, self.expected,
        )?;
        match &self.actual {
            Some(v) => write!(f, "{v:?}"),
            None => write!(f, "<token not found>"),
        }
    }
}

// ---------------------------------------------------------------------------
// パース補助
// ---------------------------------------------------------------------------

/// 期待値文字列（例: `"32px"`, `"rgb(255,128,0)"`）を `TokenValue` に変換する。
fn parse_expected_value(s: &str) -> Option<TokenValue> {
    if s.is_empty() || s == "null" {
        return None;
    }
    if let Some(px_val) = s.strip_suffix("px") {
        if let Ok(v) = px_val.parse::<f32>() {
            return Some(TokenValue::Length(v));
        }
    }
    if let Some(em_val) = s.strip_suffix("em") {
        if let Ok(v) = em_val.parse::<f32>() {
            return Some(TokenValue::Length(v));
        }
    }
    if let Some(pct_val) = s.strip_suffix('%') {
        if let Ok(v) = pct_val.parse::<f32>() {
            return Some(TokenValue::Number(v));
        }
    }
    if s.starts_with("rgb(") && s.ends_with(')') && !s.contains("rgba") {
        let inner = &s[4..s.len() - 1];
        let parts: Vec<u8> = inner
            .split(',')
            .filter_map(|p| p.trim().parse().ok())
            .collect();
        if parts.len() == 3 {
            return Some(TokenValue::Color(parts[0], parts[1], parts[2], 255));
        }
    }
    if s.starts_with("rgba(") && s.ends_with(')') {
        let rest = &s[5..s.len() - 1];
        let parts: Vec<&str> = rest.split(',').collect();
        if parts.len() == 4 {
            let r: u8 = parts[0].trim().parse().ok()?;
            let g: u8 = parts[1].trim().parse().ok()?;
            let b: u8 = parts[2].trim().parse().ok()?;
            let a: f32 = parts[3].trim().parse().ok()?;
            let a_u8 = (a * 255.0).round() as u8;
            return Some(TokenValue::Color(r, g, b, a_u8));
        }
    }
    if let Ok(v) = s.parse::<f64>() {
        return Some(TokenValue::Number(v as f32));
    }
    // テキスト値: 実体比較は避ける（build.rs が生成する &'static str と
    // 等価にならないため）
    None
}

/// トークン名が解決可能かどうかを返す。
/// 空文字列や `calc:` 接頭辞付きは skip 対象。
fn should_resolve(token: &str) -> bool {
    !token.is_empty() && !token.starts_with("calc:")
}

// ---------------------------------------------------------------------------
// テスト実行
// ---------------------------------------------------------------------------

/// 指定された spec ファイルを読み込み、すべての寸法テストを実行する。
pub fn run_dimension_tests(spec_path: &Path) -> Vec<DimensionFailure> {
    let toml_str = fs::read_to_string(spec_path).unwrap_or_else(|e| {
        panic!("spec ファイルの読み込みに失敗しました: {spec_path:?}: {e}");
    });
    let spec: Spec = toml::from_str(&toml_str).unwrap_or_else(|e| {
        panic!("spec ファイルのパースに失敗しました: {spec_path:?}: {e}");
    });

    let mut failures = Vec::new();

    for dim in &spec.dimensions {
        // トークンが解決不能なものはスキップ
        if !should_resolve(&dim.token) {
            continue;
        }

        let token_name: Option<TokenName> = token_by_name(&dim.token);
        if token_name.is_none() {
            for &scale in &[Scale::Desktop, Scale::Mobile] {
                if let Some(expected_str) = dim.value_for(scale) {
                    failures.push(DimensionFailure {
                        size: dim.size.clone(),
                        property: dim.property.clone(),
                        token: dim.token.clone(),
                        scale,
                        expected: expected_str.to_string(),
                        actual: None,
                    });
                }
            }
            continue;
        }

        for &scale in &[Scale::Desktop, Scale::Mobile] {
            let expected_str = match dim.value_for(scale) {
                Some(s) => s,
                None => continue, // 期待値がない → skip
            };
            let expected = parse_expected_value(expected_str);
            let actual = token_name.and_then(|tn| resolve(tn, Theme::Light, scale));

            if actual != expected {
                failures.push(DimensionFailure {
                    size: dim.size.clone(),
                    property: dim.property.clone(),
                    token: dim.token.clone(),
                    scale,
                    expected: expected_str.to_string(),
                    actual,
                });
            }
        }
    }

    failures
}

/// 寸法テストを実行し、失敗があればパニックする。
pub fn assert_dimensions(spec_path: impl AsRef<Path>) {
    let failures = run_dimension_tests(spec_path.as_ref());
    if failures.is_empty() {
        return;
    }
    let mut msg = format!("{} 件の寸法テストが失敗しました:\n", failures.len());
    for f in &failures {
        msg.push_str(&format!("  {f}\n"));
    }
    panic!("{msg}");
}

// ---------------------------------------------------------------------------
// テスト
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_px_returns_length() {
        assert_eq!(parse_expected_value("32px"), Some(TokenValue::Length(32.0)));
    }

    #[test]
    fn parse_em_returns_length() {
        assert_eq!(parse_expected_value("1.5em"), Some(TokenValue::Length(1.5)));
    }

    #[test]
    fn parse_percent_returns_number() {
        assert_eq!(
            parse_expected_value("100%"),
            Some(TokenValue::Number(100.0))
        );
    }

    #[test]
    fn parse_rgb_returns_color() {
        assert_eq!(
            parse_expected_value("rgb(255,128,0)"),
            Some(TokenValue::Color(255, 128, 0, 255))
        );
    }

    #[test]
    fn parse_empty_returns_none() {
        assert_eq!(parse_expected_value(""), None);
    }

    /// Button spec 寸法テスト。
    #[test]
    fn button_dimensions() {
        let spec_path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .join("spec")
            .join("button.toml");
        if spec_path.exists() {
            assert_dimensions(&spec_path);
        }
    }
}
