//! 仕様表の書式と、テスト失敗の型。

use std::collections::BTreeMap;
use std::fmt;

use contixion_widgets::tokens::{Scale, Theme, TokenValue};
use serde::Deserialize;

/// 1 コンポーネントの仕様表全体。
#[derive(Debug, Deserialize)]
pub struct Spec {
    pub meta: Meta,
    #[serde(default)]
    pub dimensions: Vec<DimensionTest>,
    #[serde(default)]
    pub colors: Vec<ColorTest>,
    #[serde(default)]
    pub behaviors: Vec<BehaviorTest>,
    #[serde(default)]
    pub appearance: Vec<AppearanceTest>,
    #[serde(default)]
    pub measure: Vec<MeasureTest>,
    #[serde(default)]
    pub accessibility: Option<AccessibilitySpec>,
}

#[derive(Debug, Deserialize)]
pub struct Meta {
    pub component: String,
}

/// 寸法テスト 1 行。
#[derive(Debug, Deserialize)]
pub struct DimensionTest {
    pub size: String,
    pub property: String,
    pub token: String,
    #[serde(default)]
    pub value: Option<String>,
    #[serde(default)]
    pub value_desktop: Option<String>,
    #[serde(default)]
    pub value_mobile: Option<String>,
}

impl DimensionTest {
    pub fn value_for(&self, scale: Scale) -> Option<&str> {
        let v = match scale {
            Scale::Desktop => self.value_desktop.as_deref(),
            Scale::Mobile => self.value_mobile.as_deref(),
        };
        v.or(self.value.as_deref())
    }
}

/// 色テスト 1 行。
#[derive(Debug, Deserialize)]
pub struct ColorTest {
    pub property: String,
    pub token: String,
}

/// 挙動テスト 1 行。
#[derive(Debug, Deserialize)]
pub struct BehaviorTest {
    pub name: String,
    #[serde(default)]
    pub initial: BTreeMap<String, String>,
    #[serde(default)]
    pub sequence: Vec<String>,
    #[serde(default)]
    pub expected: Vec<String>,
}

/// 外観テスト 1 行。
#[derive(Debug, Deserialize)]
pub struct AppearanceTest {
    pub name: String,
    #[serde(default)]
    pub size: String,
    #[serde(default)]
    pub variant: String,
    #[serde(default)]
    pub treatment: String,
    #[serde(default)]
    pub min_nodes: usize,
    #[serde(default)]
    pub texts: Vec<String>,
    #[serde(default)]
    pub max_diff: Option<f32>,
}

/// 測定行 1 行。描画ノードの値を SDD トークンの解決値と照合する (`measure.rs`)。
#[derive(Debug, Deserialize)]
pub struct MeasureTest {
    pub name: String,
    #[serde(default)]
    pub size: String,
    #[serde(default)]
    pub variant: String,
    #[serde(default)]
    pub treatment: String,
    /// `desktop` または `mobile`。
    pub scale: String,
    /// `light` または `dark`。
    #[serde(default = "default_theme")]
    pub theme: String,
    /// 根から測定ノードまでの子の添字列。空は根。
    #[serde(default)]
    pub path: Vec<usize>,
    pub property: String,
    /// 期待値の SDD トークン名。
    #[serde(default)]
    pub token: Option<String>,
    /// 色のアルファに乗じる SDD トークン名。
    #[serde(default)]
    pub opacity: Option<String>,
    /// 期待値の固定値 (`unsourced = true` の行だけ)。
    #[serde(default)]
    pub pinned: Option<String>,
    /// SDD に根拠がない値。
    #[serde(default)]
    pub unsourced: bool,
}

fn default_theme() -> String {
    "light".to_owned()
}

/// アクセシビリティ仕様。
#[derive(Debug, Deserialize)]
pub struct AccessibilitySpec {
    pub role: String,
}

/// 寸法テスト失敗。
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
        write!(
            f,
            "[DIMENSION] size={} property={} token=\"{}\" scale={:?}: 期待値=\"{}\", 実際={:?}",
            self.size, self.property, self.token, self.scale, self.expected, self.actual
        )
    }
}

/// 色テスト失敗。
#[derive(Debug)]
pub struct ColorFailure {
    pub property: String,
    pub token: String,
    pub theme: Theme,
    pub message: String,
}

impl fmt::Display for ColorFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "[COLOR] property={} token=\"{}\" theme={:?}: {}",
            self.property, self.token, self.theme, self.message
        )
    }
}

/// 挙動テスト失敗。
#[derive(Debug)]
pub struct BehaviorFailure {
    pub name: String,
    pub message: String,
}

impl fmt::Display for BehaviorFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[BEHAVIOR] scenario=\"{}\": {}", self.name, self.message)
    }
}

/// 外観テスト失敗。
#[derive(Debug)]
pub struct AppearanceFailure {
    pub name: String,
    pub message: String,
}

impl fmt::Display for AppearanceFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[APPEARANCE] test=\"{}\": {}", self.name, self.message)
    }
}

/// 測定テスト失敗。
#[derive(Debug)]
pub struct MeasureFailure {
    pub name: String,
    pub message: String,
}

impl fmt::Display for MeasureFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[MEASURE] row=\"{}\": {}", self.name, self.message)
    }
}

/// アクセシビリティテスト失敗。
#[derive(Debug)]
pub struct AccessibilityFailure {
    pub expected_role: String,
    pub actual_role: String,
}

impl fmt::Display for AccessibilityFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "[A11Y] expected role=\"{}\", actual role=\"{}\"",
            self.expected_role, self.actual_role
        )
    }
}
