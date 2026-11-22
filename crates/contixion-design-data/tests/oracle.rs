//! 値オラクル: 旧 `contixion-tokens` の全トークンについて、新 `contixion-design-data` の解決値と比較する。
//! 差分は `tests/expected_diffs.toml` の全セルと過不足なく一致しなければならない。

use std::collections::BTreeMap;
use std::error::Error;
use std::fs;
use std::path::PathBuf;

use contixion_design_data::{ColorScheme, Contrast, ModeContext, Scale, TokenId, TokenValue};
use contixion_tokens::{TokenName, token_by_name};
use serde::Deserialize;
use serde_json::Value;

type TestResult = Result<(), Box<dyn Error>>;

/// 値の正規形。旧新の `TokenValue` を同じ型で比較する。
#[derive(Debug, Clone, PartialEq)]
enum Canon {
    Missing,
    Color(u8, u8, u8, u8),
    Length(f32),
    Number(f32),
    Text(String),
}

impl Canon {
    fn from_old(value: Option<contixion_tokens::TokenValue>) -> Self {
        use contixion_tokens::TokenValue as Old;
        match value {
            None => Self::Missing,
            Some(Old::Color(r, g, b, a)) => Self::Color(r, g, b, a),
            Some(Old::Length(v)) => Self::Length(v),
            Some(Old::Number(v)) => Self::Number(v),
            Some(Old::Text(t)) => Self::Text(t.to_owned()),
        }
    }

    fn from_new(value: Option<TokenValue>) -> Self {
        match value {
            None => Self::Missing,
            Some(TokenValue::Color(r, g, b, a)) => Self::Color(r, g, b, a),
            Some(TokenValue::Length(v)) => Self::Length(v),
            Some(TokenValue::Number(v)) => Self::Number(v),
            Some(TokenValue::Text(t)) => Self::Text(t.to_owned()),
        }
    }

    /// `none`, `C:r,g,b,a`, `L:<数>`, `N:<数>`, `T:<文字列>`。
    fn parse(text: &str) -> Result<Self, Box<dyn Error>> {
        if text == "none" {
            return Ok(Self::Missing);
        }
        let (kind, body) = text
            .split_once(':')
            .ok_or_else(|| format!("値の書式が不正: {text}"))?;
        Ok(match kind {
            "C" => {
                let parts: Vec<u8> = body
                    .split(',')
                    .map(str::parse::<u8>)
                    .collect::<Result<_, _>>()?;
                let [r, g, b, a] = parts[..] else {
                    return Err(format!("色の成分が 4 つでない: {text}").into());
                };
                Self::Color(r, g, b, a)
            }
            "L" => Self::Length(body.parse()?),
            "N" => Self::Number(body.parse()?),
            "T" => Self::Text(body.to_owned()),
            _ => return Err(format!("値の種別が不正: {text}").into()),
        })
    }
}

#[derive(Debug, Deserialize)]
struct Expected {
    reasons: BTreeMap<String, String>,
    diff: Vec<ExpectedDiff>,
}

#[derive(Debug, Deserialize)]
struct ExpectedDiff {
    name: String,
    theme: String,
    scale: String,
    old: String,
    new: String,
    reason: String,
}

fn crate_path(relative: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(relative)
}

fn legacy_tokens() -> Result<BTreeMap<String, Value>, Box<dyn Error>> {
    let text = fs::read_to_string(crate_path("../contixion-tokens/data/adobe-tokens.json"))?;
    Ok(serde_json::from_str(&text)?)
}

/// 旧形式のトークンが自身で持つ uuid。別名 (`ref`) の先に複製された枝は含めない。
fn own_uuids(node: &Value, out: &mut Vec<String>) {
    let Some(object) = node.as_object() else {
        return;
    };
    if let Some(uuid) = object.get("uuid").and_then(Value::as_str) {
        out.push(uuid.to_owned());
    }
    let leaf = object.contains_key("value") && !object.contains_key("sets");
    if object.contains_key("ref") || leaf {
        return;
    }
    if let Some(sets) = object.get("sets").and_then(Value::as_object) {
        for child in sets.values() {
            own_uuids(child, out);
        }
    }
}

/// `legacyKey` を優先し、なければ旧 uuid で新トークンを引く。複数の経路が食い違えば `Err`。
fn new_token(name: &str, node: &Value) -> Result<Option<TokenId>, String> {
    let mut uuids = Vec::new();
    own_uuids(node, &mut uuids);
    let by_uuid: Vec<TokenId> = uuids
        .iter()
        .filter_map(|uuid| contixion_design_data::token_by_uuid(uuid))
        .collect();
    let chosen =
        contixion_design_data::token_by_legacy_key(name).or_else(|| by_uuid.first().copied());
    match chosen {
        Some(id) if by_uuid.iter().any(|&other| other != id) => {
            Err(format!("{name}: legacyKey と uuid の対応が食い違う"))
        }
        other => Ok(other),
    }
}

const THEMES: [(&str, contixion_tokens::Theme, ColorScheme); 2] = [
    ("light", contixion_tokens::Theme::Light, ColorScheme::Light),
    ("dark", contixion_tokens::Theme::Dark, ColorScheme::Dark),
];

const SCALES: [(&str, contixion_tokens::Scale, Scale); 2] = [
    ("desktop", contixion_tokens::Scale::Desktop, Scale::Desktop),
    ("mobile", contixion_tokens::Scale::Mobile, Scale::Mobile),
];

type Cell = (String, String, String);

/// 旧新の差分セル `(名前, theme, scale)` → `(旧, 新)`。旧名のうち新に対応するトークンがないものは `Err`。
fn measured_diffs() -> Result<BTreeMap<Cell, (Canon, Canon)>, Box<dyn Error>> {
    let mut diffs = BTreeMap::new();
    for (name, node) in &legacy_tokens()? {
        let old_token: TokenName =
            token_by_name(name).ok_or_else(|| format!("{name}: 旧 contixion-tokens にない"))?;
        let new_id = new_token(name, node)?
            .ok_or_else(|| format!("{name}: 新 contixion-design-data に対応するトークンがない"))?;
        for (theme_name, old_theme, color_scheme) in THEMES {
            for (scale_name, old_scale, scale) in SCALES {
                let old =
                    Canon::from_old(contixion_tokens::resolve(old_token, old_theme, old_scale));
                let context = ModeContext {
                    color_scheme,
                    scale,
                    contrast: Contrast::Regular,
                };
                let new = Canon::from_new(contixion_design_data::resolve(new_id, context));
                if old != new {
                    diffs.insert(
                        (name.clone(), theme_name.to_owned(), scale_name.to_owned()),
                        (old, new),
                    );
                }
            }
        }
    }
    Ok(diffs)
}

fn expected_diffs() -> Result<BTreeMap<Cell, (Canon, Canon)>, Box<dyn Error>> {
    let expected: Expected = toml::from_str(&fs::read_to_string(crate_path(
        "tests/expected_diffs.toml",
    ))?)?;
    let mut table = BTreeMap::new();
    for diff in expected.diff {
        if !expected.reasons.contains_key(&diff.reason) {
            return Err(format!("{}: 理由 {} が [reasons] にない", diff.name, diff.reason).into());
        }
        let cell = (diff.name.clone(), diff.theme, diff.scale);
        let value = (Canon::parse(&diff.old)?, Canon::parse(&diff.new)?);
        if table.insert(cell, value).is_some() {
            return Err(format!("{}: 期待差分が重複している", diff.name).into());
        }
    }
    Ok(table)
}

#[test]
fn every_legacy_name_has_a_new_token_with_consistent_identity() -> TestResult {
    for (name, node) in &legacy_tokens()? {
        let id = new_token(name, node)?;
        assert!(id.is_some(), "{name}");
    }
    Ok(())
}

#[test]
fn value_differences_equal_the_expected_table() -> TestResult {
    let measured = measured_diffs()?;
    let expected = expected_diffs()?;
    let unexpected: Vec<_> = measured
        .iter()
        .filter(|(cell, value)| expected.get(*cell) != Some(*value))
        .collect();
    let missing: Vec<_> = expected
        .iter()
        .filter(|(cell, value)| measured.get(*cell) != Some(*value))
        .collect();
    assert!(
        unexpected.is_empty(),
        "期待表にない差分または値の不一致: {unexpected:?}"
    );
    assert!(
        missing.is_empty(),
        "期待表にあるが測定されない差分: {missing:?}"
    );
    Ok(())
}
