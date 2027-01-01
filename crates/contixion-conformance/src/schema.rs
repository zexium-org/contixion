use std::collections::BTreeMap;
use std::fmt;

use contixion_widgets::tokens::{Scale, Theme, TokenValue};
use serde::Deserialize;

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

#[derive(Debug, Deserialize)]
pub struct ColorTest {
    pub property: String,
    pub token: String,
}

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

#[derive(Debug, Deserialize)]
pub struct MeasureTest {
    pub name: String,
    #[serde(default)]
    pub size: String,
    #[serde(default)]
    pub variant: String,
    #[serde(default)]
    pub treatment: String,
    pub scale: String,
    #[serde(default = "default_theme")]
    pub theme: String,
    #[serde(default)]
    pub path: Vec<usize>,
    pub property: String,
    #[serde(default)]
    pub token: Option<String>,
    #[serde(default)]
    pub opacity: Option<String>,
    #[serde(default)]
    pub pinned: Option<String>,
    #[serde(default)]
    pub unsourced: bool,
}

fn default_theme() -> String {
    "light".to_owned()
}

#[derive(Debug, Deserialize)]
pub struct AccessibilitySpec {
    pub role: String,
}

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
            "[DIMENSION] size={} property={} token=\"{}\" scale={:?}: expected=\"{}\", actual={:?}",
            self.size, self.property, self.token, self.scale, self.expected, self.actual
        )
    }
}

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
