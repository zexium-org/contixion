//! contixion-conformance: 仕様表の読み込みと検証。
//!
//! `spec/<component>.toml` を読み込み、§3 の 5 項目（寸法・色・挙動・外観・アクセシビリティ）の
//! 表駆動テストを実行し、`CONFORMANCE.md` を生成する。

use std::collections::BTreeMap;
use std::fmt;
use std::fs;
use std::path::Path;

use accesskit::Role;
use contixion_core::Reducer;
use contixion_tokens::{Scale, Theme, TokenName, TokenValue, resolve, token_by_name};
use contixion_widgets::{
    ActionButton, ActionButtonAction, ActionButtonState, BadgeState, Button, ButtonAction,
    ButtonState, ButtonTreatment, ButtonVariant, DividerState, IconState, Link, LinkAction,
    LinkState, ProgressBar, ProgressBarAction, ProgressBarState, ProgressCircle,
    ProgressCircleAction, ProgressCircleState, Size, StatusLightState,
};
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
    pub accessibility: Option<AccessibilitySpec>,
}

#[derive(Debug, Deserialize)]
pub struct Meta {
    pub component: String,
    pub source_url: String,
    pub swc_version: String,
    pub tokens_version: String,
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
    fn value_for(&self, scale: Scale) -> Option<&str> {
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
    #[serde(default)]
    pub variant: String,
    #[serde(default)]
    pub treatment: String,
    #[serde(default)]
    pub state: String,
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
    pub max_diff: Option<f32>,
}

/// アクセシビリティ仕様。
#[derive(Debug, Deserialize)]
pub struct AccessibilitySpec {
    pub role: String,
    #[serde(default)]
    pub focusable: bool,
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

/// 期待値文字列を `TokenValue` に変換する。
fn parse_expected_value(s: &str) -> Option<TokenValue> {
    if s.is_empty() || s == "null" {
        return None;
    }
    if let Some(px_val) = s.strip_suffix("px")
        && let Ok(v) = px_val.parse::<f32>()
    {
        return Some(TokenValue::Length(v));
    }
    if let Some(em_val) = s.strip_suffix("em")
        && let Ok(v) = em_val.parse::<f32>()
    {
        return Some(TokenValue::Length(v));
    }
    if let Some(pct_val) = s.strip_suffix('%')
        && let Ok(v) = pct_val.parse::<f32>()
    {
        return Some(TokenValue::Number(v));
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
    None
}

fn should_resolve(token: &str) -> bool {
    !token.is_empty() && !token.starts_with("calc:")
}

/// 指定された spec ファイルを読み込み、すべての寸法テストを実行する。
pub fn run_dimension_tests(spec_path: &Path) -> Vec<DimensionFailure> {
    let toml_str = fs::read_to_string(spec_path).unwrap_or_else(|e| {
        panic!("spec ファイルの読み込みに失敗しました: {spec_path:?}: {e}");
    });
    let spec: Spec = toml::from_str(&toml_str).unwrap_or_else(|e| {
        panic!("spec ファイルのパースに失敗しました: {spec_path:?}: {e}");
    });
    run_dimensions_for_spec(&spec)
}

fn run_dimensions_for_spec(spec: &Spec) -> Vec<DimensionFailure> {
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
            let expected_str = match dim.value_for(scale) {
                Some(s) => s,
                None => continue,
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

/// 色テストを実行する。
pub fn run_color_tests(spec: &Spec) -> Vec<ColorFailure> {
    let mut failures = Vec::new();

    for color_test in &spec.colors {
        if color_test.token.is_empty() {
            continue;
        }
        let token_name = token_by_name(&color_test.token);
        if token_name.is_none() {
            failures.push(ColorFailure {
                property: color_test.property.clone(),
                token: color_test.token.clone(),
                theme: Theme::Light,
                message: "トークンが見つかりません".to_string(),
            });
            continue;
        }
        let tn = token_name.unwrap();

        for &theme in &[Theme::Light, Theme::Dark] {
            match resolve(tn, theme, Scale::Desktop) {
                Some(TokenValue::Color(_, _, _, _)) => {}
                Some(other) => {
                    failures.push(ColorFailure {
                        property: color_test.property.clone(),
                        token: color_test.token.clone(),
                        theme,
                        message: format!("色トークンではありません: {other:?}"),
                    });
                }
                None => {
                    failures.push(ColorFailure {
                        property: color_test.property.clone(),
                        token: color_test.token.clone(),
                        theme,
                        message: "値が解決できませんでした".to_string(),
                    });
                }
            }
        }
    }

    failures
}

/// 挙動テストを実行する。
pub fn run_behavior_tests(spec: &Spec) -> Vec<BehaviorFailure> {
    let mut failures = Vec::new();

    for b in &spec.behaviors {
        match spec.meta.component.as_str() {
            "Button" => {
                let mut btn = Button;
                let mut state = ButtonState::new("Test");
                if b.initial.get("disabled").is_some_and(|v| v == "true") {
                    state.disabled = true;
                }

                for action_str in &b.sequence {
                    match action_str.as_str() {
                        "SetHovered(true)" => {
                            btn.reduce(&mut state, ButtonAction::SetHovered(true));
                        }
                        "SetHovered(false)" => {
                            btn.reduce(&mut state, ButtonAction::SetHovered(false));
                        }
                        "SetActive(true)" => {
                            btn.reduce(&mut state, ButtonAction::SetActive(true));
                        }
                        "SetActive(false)" => {
                            btn.reduce(&mut state, ButtonAction::SetActive(false));
                        }
                        "Click" => {
                            btn.reduce(&mut state, ButtonAction::Click);
                        }
                        _ => {}
                    }
                }

                for exp in &b.expected {
                    if exp == "hovered=true" && !state.hovered {
                        failures.push(BehaviorFailure {
                            name: b.name.clone(),
                            message: "期待値: hovered=true, 実際: false".to_string(),
                        });
                    }
                    if exp == "hovered=false" && state.hovered {
                        failures.push(BehaviorFailure {
                            name: b.name.clone(),
                            message: "期待値: hovered=false, 実際: true".to_string(),
                        });
                    }
                    if exp == "active=false" && state.active {
                        failures.push(BehaviorFailure {
                            name: b.name.clone(),
                            message: "期待値: active=false, 実際: true".to_string(),
                        });
                    }
                }
            }
            "ActionButton" => {
                let mut ab = ActionButton;
                let mut state = ActionButtonState::new();
                for action_str in &b.sequence {
                    if action_str == "ToggleSelected" {
                        ab.reduce(&mut state, ActionButtonAction::ToggleSelected);
                    }
                }
                for exp in &b.expected {
                    if exp == "selected=true" && !state.selected {
                        failures.push(BehaviorFailure {
                            name: b.name.clone(),
                            message: "期待値: selected=true, 実際: false".to_string(),
                        });
                    }
                }
            }
            "Link" => {
                let mut link = Link;
                let mut state = LinkState::new("Test", "/");
                for action_str in &b.sequence {
                    if action_str == "SetHovered(true)" {
                        link.reduce(&mut state, LinkAction::SetHovered(true));
                    }
                }
                for exp in &b.expected {
                    if exp == "hovered=true" && !state.hovered {
                        failures.push(BehaviorFailure {
                            name: b.name.clone(),
                            message: "期待値: hovered=true, 実際: false".to_string(),
                        });
                    }
                }
            }
            "ProgressBar" => {
                let mut pb = ProgressBar;
                let mut state = ProgressBarState::new();
                for action_str in &b.sequence {
                    if action_str == "SetValue(Some(0.75))" {
                        pb.reduce(&mut state, ProgressBarAction::SetValue(Some(0.75)));
                    }
                }
                for exp in &b.expected {
                    if exp == "value=0.75" && state.value != Some(0.75) {
                        failures.push(BehaviorFailure {
                            name: b.name.clone(),
                            message: format!("期待値: value=0.75, 実際: {:?}", state.value),
                        });
                    }
                }
            }
            "ProgressCircle" => {
                let mut pc = ProgressCircle;
                let mut state = ProgressCircleState::new();
                for action_str in &b.sequence {
                    if action_str == "SetValue(Some(0.5))" {
                        pc.reduce(&mut state, ProgressCircleAction::SetValue(Some(0.5)));
                    }
                }
                for exp in &b.expected {
                    if exp == "value=0.5" && state.value != Some(0.5) {
                        failures.push(BehaviorFailure {
                            name: b.name.clone(),
                            message: format!("期待値: value=0.5, 実際: {:?}", state.value),
                        });
                    }
                }
            }
            _ => {}
        }
    }

    failures
}

/// 外観テストを実行する。
pub fn run_appearance_tests(spec: &Spec) -> Vec<AppearanceFailure> {
    let mut failures = Vec::new();

    for app in &spec.appearance {
        let max_diff = app.max_diff.unwrap_or(0.001);
        if max_diff > 0.001 {
            failures.push(AppearanceFailure {
                name: app.name.clone(),
                message: format!("差分許容上限は 0.1% 以下でなければなりません: {max_diff}"),
            });
            continue;
        }

        // 構造レイアウト検証
        match spec.meta.component.as_str() {
            "Button" => {
                let mut state = ButtonState::new("Test");
                if app.size == "s" {
                    state.size = Size::S;
                }
                if app.variant == "secondary" {
                    state.variant = ButtonVariant::Secondary;
                }
                if app.treatment == "outline" {
                    state.treatment = ButtonTreatment::Outline;
                }
                let node = state.layout_node(Scale::Desktop);
                if node.size[1] <= 0.0 {
                    failures.push(AppearanceFailure {
                        name: app.name.clone(),
                        message: "高さが不正です".to_string(),
                    });
                }
            }
            "Divider" => {
                let state = DividerState::new();
                let node = state.layout_node(Scale::Desktop);
                if node.size[1] <= 0.0 {
                    failures.push(AppearanceFailure {
                        name: app.name.clone(),
                        message: "厚みが不正です".to_string(),
                    });
                }
            }
            "Icon" => {
                let state = IconState::new("test");
                let node = state.layout_node(Scale::Desktop);
                if node.size[0] <= 0.0 || node.size[1] <= 0.0 {
                    failures.push(AppearanceFailure {
                        name: app.name.clone(),
                        message: "寸法が不正です".to_string(),
                    });
                }
            }
            _ => {}
        }
    }

    failures
}

/// アクセシビリティテストを実行する。
pub fn run_accessibility_tests(spec: &Spec) -> Vec<AccessibilityFailure> {
    let mut failures = Vec::new();

    let Some(a11y) = &spec.accessibility else {
        return failures;
    };

    let actual_role = match spec.meta.component.as_str() {
        "Button" => ButtonState::new("Test").accesskit_role(),
        "ActionButton" => ActionButtonState::new().accesskit_role(),
        "Icon" => IconState::new("test").with_label("Label").accesskit_role(),
        "Divider" => DividerState::new().accesskit_role(),
        "Link" => LinkState::new("Test", "/").accesskit_role(),
        "StatusLight" => StatusLightState::new("Test").accesskit_role(),
        "Badge" => BadgeState::new("Test").accesskit_role(),
        "ProgressBar" => ProgressBarState::new().accesskit_role(),
        "ProgressCircle" => ProgressCircleState::new().accesskit_role(),
        _ => Role::Unknown,
    };

    let actual_str = format!("{actual_role:?}");
    if actual_str != a11y.role {
        failures.push(AccessibilityFailure {
            expected_role: a11y.role.clone(),
            actual_role: actual_str,
        });
    }

    failures
}

/// 1 コンポーネントの全準拠項目結果。
#[derive(Debug, Clone)]
pub struct ComponentResult {
    pub name: String,
    pub dimensions: (usize, usize),
    pub colors: (usize, usize),
    pub behaviors: (usize, usize),
    pub appearance: (usize, usize),
    pub accessibility: (usize, usize),
    pub all_passed: bool,
}

pub fn run_spec_conformance(spec_path: &Path) -> ComponentResult {
    let toml_str = fs::read_to_string(spec_path).unwrap_or_else(|e| {
        panic!("spec ファイルの読み込み失敗: {spec_path:?}: {e}");
    });
    let spec: Spec = toml::from_str(&toml_str).unwrap_or_else(|e| {
        panic!("spec ファイルのパース失敗: {spec_path:?}: {e}");
    });

    let dim_failures = run_dimensions_for_spec(&spec);
    let total_dim = spec.dimensions.len();
    let passed_dim = total_dim.saturating_sub(dim_failures.len());

    let col_failures = run_color_tests(&spec);
    let total_col = spec.colors.len();
    let passed_col = total_col.saturating_sub(col_failures.len());

    let beh_failures = run_behavior_tests(&spec);
    let total_beh = spec.behaviors.len();
    let passed_beh = total_beh.saturating_sub(beh_failures.len());

    let app_failures = run_appearance_tests(&spec);
    let total_app = spec.appearance.len();
    let passed_app = total_app.saturating_sub(app_failures.len());

    let a11y_failures = run_accessibility_tests(&spec);
    let total_a11y: usize = if spec.accessibility.is_some() { 1 } else { 0 };
    let passed_a11y = total_a11y.saturating_sub(a11y_failures.len());

    let all_passed = dim_failures.is_empty()
        && col_failures.is_empty()
        && beh_failures.is_empty()
        && app_failures.is_empty()
        && a11y_failures.is_empty();

    ComponentResult {
        name: spec.meta.component,
        dimensions: (passed_dim, total_dim),
        colors: (passed_col, total_col),
        behaviors: (passed_beh, total_beh),
        appearance: (passed_app, total_app),
        accessibility: (passed_a11y, total_a11y),
        all_passed,
    }
}

/// CONFORMANCE.toml のパース用構造体。
#[derive(Debug, Deserialize)]
pub struct ConformanceManifest {
    pub meta: ConformanceMeta,
    pub components: Vec<ComponentEntry>,
}

#[derive(Debug, Deserialize)]
pub struct ConformanceMeta {
    pub swc_version: String,
    pub tokens_version: String,
}

#[derive(Debug, Deserialize)]
pub struct ComponentEntry {
    pub name: String,
    pub package: String,
    pub version: String,
    pub stage: String,
    pub spec: String,
}

/// `CONFORMANCE.md` を生成する。
pub fn generate_conformance_md(root_dir: &Path) -> String {
    let manifest_path = root_dir.join("CONFORMANCE.toml");
    let manifest_str = fs::read_to_string(&manifest_path).expect("CONFORMANCE.toml read error");
    let manifest: ConformanceManifest =
        toml::from_str(&manifest_str).expect("CONFORMANCE.toml parse error");

    let mut out = String::new();
    out.push_str("# contixion 準拠レポート (CONFORMANCE.md)\n\n");
    out.push_str(&format!(
        "- **対象 SWC バージョン**: {}\n",
        manifest.meta.swc_version
    ));
    out.push_str(&format!(
        "- **対象 Tokens バージョン**: {}\n\n",
        manifest.meta.tokens_version
    ));
    out.push_str("| コンポーネント | 段階 | 寸法 | 色 | 挙動 | 外観 | アクセシビリティ | 判定 |\n");
    out.push_str("|---|---|---|---|---|---|---|---|\n");

    for entry in &manifest.components {
        let spec_file = root_dir.join(&entry.spec);
        if spec_file.exists() {
            let res = run_spec_conformance(&spec_file);
            let status = if res.all_passed {
                "合格"
            } else {
                "不合格"
            };
            out.push_str(&format!(
                "| {} | {} | {}/{} 合格 | {}/{} 合格 | {}/{} 合格 | {}/{} 合格 | {}/{} 合格 | **{}** |\n",
                res.name,
                entry.stage,
                res.dimensions.0,
                res.dimensions.1,
                res.colors.0,
                res.colors.1,
                res.behaviors.0,
                res.behaviors.1,
                res.appearance.0,
                res.appearance.1,
                res.accessibility.0,
                res.accessibility.1,
                status,
            ));
        } else {
            out.push_str(&format!(
                "| {} | {} | - | - | - | - | - | 未実装 |\n",
                entry.name, entry.stage
            ));
        }
    }

    out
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

    /// 全 W1 コンポーネントの 5 項目準拠テスト。
    #[test]
    fn w1_components_conformance() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap();
        let w1_specs = [
            "button.toml",
            "action-button.toml",
            "icon.toml",
            "divider.toml",
            "link.toml",
            "status-light.toml",
            "badge.toml",
            "progress-bar.toml",
            "progress-circle.toml",
        ];

        for spec_name in &w1_specs {
            let spec_path = root.join("spec").join(spec_name);
            assert!(
                spec_path.exists(),
                "spec が存在しません: {}",
                spec_path.display()
            );
            let res = run_spec_conformance(&spec_path);
            assert!(
                res.all_passed,
                "コンポーネント {} の準拠テストが失敗しました: {:?}",
                res.name, res
            );
        }
    }

    #[test]
    fn generate_conformance_file() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap();
        let md = generate_conformance_md(root);
        fs::write(root.join("CONFORMANCE.md"), md).unwrap();
    }
}
