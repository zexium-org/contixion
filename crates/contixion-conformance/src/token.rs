//! 寸法・色テスト。仕様表の期待値をトークンの解決結果と照合する。

use std::fs;
use std::path::Path;

use contixion_tokens::{Scale, Theme, TokenName, TokenValue, resolve, token_by_name};

use crate::schema::{ColorFailure, DimensionFailure, Spec};

/// 期待値文字列を `TokenValue` に変換する。
fn parse_expected_value(text: &str) -> Option<TokenValue> {
    if text.is_empty() || text == "null" {
        return None;
    }
    for (suffix, length) in [("px", true), ("em", true), ("%", false)] {
        if let Some(number) = text.strip_suffix(suffix)
            && let Ok(value) = number.parse::<f32>()
        {
            return Some(if length {
                TokenValue::Length(value)
            } else {
                TokenValue::Number(value)
            });
        }
    }
    if let Some(inner) = text
        .strip_prefix("rgb(")
        .and_then(|rest| rest.strip_suffix(')'))
    {
        let parts: Vec<u8> = inner
            .split(',')
            .filter_map(|part| part.trim().parse().ok())
            .collect();
        if let [red, green, blue] = parts[..] {
            return Some(TokenValue::Color(red, green, blue, 255));
        }
    }
    if let Some(inner) = text
        .strip_prefix("rgba(")
        .and_then(|rest| rest.strip_suffix(')'))
    {
        let parts: Vec<&str> = inner.split(',').collect();
        if let [red, green, blue, alpha] = parts[..] {
            return Some(TokenValue::Color(
                red.trim().parse().ok()?,
                green.trim().parse().ok()?,
                blue.trim().parse().ok()?,
                alpha_u8(alpha.trim().parse().ok()?),
            ));
        }
    }
    text.parse::<f32>().ok().map(TokenValue::Number)
}

/// 0.0..=1.0 の不透明度を 0..=255 へ四捨五入する。範囲外は端に飽和する。
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "`as` の float から整数への変換は飽和し、負値と NaN は 0 になる"
)]
fn alpha_u8(alpha: f32) -> u8 {
    (alpha * 255.0).round() as u8
}

fn should_resolve(token: &str) -> bool {
    !token.is_empty() && !token.starts_with("calc:")
}

/// 指定された spec ファイルを読み込み、すべての寸法テストを実行する。
#[must_use]
/// # Panics
///
/// spec ファイルを読み込めない、またはパースできない場合 panic する。
pub fn run_dimension_tests(spec_path: &Path) -> Vec<DimensionFailure> {
    let toml_str = fs::read_to_string(spec_path).unwrap_or_else(|e| {
        panic!(
            "spec ファイルの読み込みに失敗しました: {}: {e}",
            spec_path.display()
        );
    });
    let spec: Spec = toml::from_str(&toml_str).unwrap_or_else(|e| {
        panic!(
            "spec ファイルのパースに失敗しました: {}: {e}",
            spec_path.display()
        );
    });
    run_dimensions_for_spec(&spec)
}

pub fn run_dimensions_for_spec(spec: &Spec) -> Vec<DimensionFailure> {
    let mut failures = Vec::new();

    for dim in &spec.dimensions {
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
            let Some(expected_str) = dim.value_for(scale) else {
                continue;
            };
            let Some(expected_token_val) = parse_expected_value(expected_str) else {
                continue;
            };

            let actual = resolve(token_name.unwrap(), Theme::Light, scale);
            let matches = match (expected_token_val, actual) {
                (TokenValue::Length(e), Some(TokenValue::Length(a)))
                | (TokenValue::Number(e), Some(TokenValue::Number(a))) => (e - a).abs() < 0.01,
                (TokenValue::Color(er, eg, eb, ea), Some(TokenValue::Color(ar, ag, ab, aa))) => {
                    er == ar && eg == ag && eb == ab && ea == aa
                }
                _ => false,
            };

            if !matches {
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

/// 色テストを実行する。
#[must_use]
pub fn run_color_tests(spec: &Spec) -> Vec<ColorFailure> {
    let mut failures = Vec::new();

    for col in &spec.colors {
        if !should_resolve(&col.token) {
            continue;
        }

        let token_name: Option<TokenName> = token_by_name(&col.token);
        let Some(tn) = token_name else {
            failures.push(ColorFailure {
                property: col.property.clone(),
                token: col.token.clone(),
                theme: Theme::Light,
                message: format!("未解決のカラートークン: {}", col.token),
            });
            continue;
        };

        for &theme in &[Theme::Light, Theme::Dark] {
            let actual = resolve(tn, theme, Scale::Desktop);
            match actual {
                Some(TokenValue::Color(..)) => {}
                Some(other) => {
                    failures.push(ColorFailure {
                        property: col.property.clone(),
                        token: col.token.clone(),
                        theme,
                        message: format!("値が Color ではありません: {other:?}"),
                    });
                }
                None => {
                    failures.push(ColorFailure {
                        property: col.property.clone(),
                        token: col.token.clone(),
                        theme,
                        message: "値が None です".to_string(),
                    });
                }
            }
        }
    }

    failures
}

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
}
