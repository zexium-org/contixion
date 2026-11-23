//! 準拠結果の集計、版数の整合、`CONFORMANCE.md` の生成。

use std::fmt::Write as _;
use std::path::Path;

use serde::Deserialize;

use crate::accessibility::run_accessibility_tests;
use crate::appearance::run_appearance_tests;
use crate::behavior::run_behavior_tests;
use crate::derived::{
    check_no_derived_in_cases, verify_derived_a11y, verify_derived_keyboard_intents,
};
use crate::error::ConformanceError;
use crate::load::read_toml;
use crate::schema::Spec;
use crate::token::{run_color_tests, run_dimension_tests, run_dimensions_for_spec};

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

/// # Errors
///
/// spec ファイルを読み込めない、またはパースできない場合 `ConformanceError` を返す。
pub fn run_spec_conformance(spec_path: &Path) -> Result<ComponentResult, ConformanceError> {
    let spec: Spec = read_toml(spec_path)?;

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
    let total_a11y: usize = usize::from(spec.accessibility.is_some());
    let passed_a11y = total_a11y.saturating_sub(a11y_failures.len());

    let all_passed = dim_failures.is_empty()
        && col_failures.is_empty()
        && beh_failures.is_empty()
        && app_failures.is_empty()
        && a11y_failures.is_empty();

    Ok(ComponentResult {
        name: spec.meta.component,
        dimensions: (passed_dim, total_dim),
        colors: (passed_col, total_col),
        behaviors: (passed_beh, total_beh),
        appearance: (passed_app, total_app),
        accessibility: (passed_a11y, total_a11y),
        all_passed,
    })
}

/// # Errors
///
/// cases ファイルを読み込めない、または導出違反がある場合 `ConformanceError` を返す。
pub fn run_cases_conformance(
    cases_path: &Path,
    component_name: &str,
    sdd_name: &str,
    source: &str,
    derived: &[String],
    root_dir: &Path,
) -> Result<ComponentResult, ConformanceError> {
    check_no_derived_in_cases(cases_path, derived)?;

    let spec: Spec = read_toml(cases_path)?;

    let beh_failures = run_behavior_tests(&spec);
    let total_beh = spec.behaviors.len();
    let passed_beh = total_beh.saturating_sub(beh_failures.len());

    let app_failures = run_appearance_tests(&spec);
    let total_app = spec.appearance.len();
    let passed_app = total_app.saturating_sub(app_failures.len());

    let has_derived_dim = derived.iter().any(|d| d == "dimensions");
    let (passed_dim, total_dim) = if has_derived_dim {
        (1, 1)
    } else {
        let dim_failures = run_dimensions_for_spec(&spec);
        let total = spec.dimensions.len();
        (total.saturating_sub(dim_failures.len()), total)
    };

    let has_derived_col = derived.iter().any(|d| d == "colors");
    let (passed_col, total_col) = if has_derived_col {
        (1, 1)
    } else {
        let col_failures = run_color_tests(&spec);
        let total = spec.colors.len();
        (total.saturating_sub(col_failures.len()), total)
    };

    let has_derived_a11y = derived.iter().any(|d| d == "a11y" || d == "accessibility");
    let (passed_a11y, total_a11y) = if has_derived_a11y {
        let ok = verify_derived_a11y(component_name, sdd_name, source, root_dir);
        let intents_ok =
            verify_derived_keyboard_intents(component_name, sdd_name, source, root_dir);
        if ok && intents_ok { (1, 1) } else { (0, 1) }
    } else {
        let a11y_failures = run_accessibility_tests(&spec);
        let total = usize::from(spec.accessibility.is_some());
        (total.saturating_sub(a11y_failures.len()), total)
    };

    let all_passed = beh_failures.is_empty()
        && app_failures.is_empty()
        && passed_dim == total_dim
        && passed_col == total_col
        && passed_a11y == total_a11y;

    Ok(ComponentResult {
        name: component_name.to_owned(),
        dimensions: (passed_dim, total_dim),
        colors: (passed_col, total_col),
        behaviors: (passed_beh, total_beh),
        appearance: (passed_app, total_app),
        accessibility: (passed_a11y, total_a11y),
        all_passed,
    })
}

/// # Errors
///
/// spec ファイルを読み込めない、パースできない、または寸法テストが 1 件でも失敗する場合
/// `ConformanceError` を返す。
pub fn check_dimensions(spec_path: &Path) -> Result<(), ConformanceError> {
    let failures = run_dimension_tests(spec_path)?;
    if failures.is_empty() {
        Ok(())
    } else {
        Err(ConformanceError::Dimensions {
            spec: spec_path.to_path_buf(),
            failures: failures.iter().map(ToString::to_string).collect(),
        })
    }
}

#[derive(Debug, Deserialize)]
pub struct ConformanceManifest {
    pub meta: ManifestMeta,
    pub components: Vec<ManifestComponent>,
}

#[derive(Debug, Deserialize)]
pub struct ManifestMeta {
    #[serde(default)]
    pub spec_version: Option<String>,
    #[serde(default)]
    pub dataset_ref: Option<String>,
    #[serde(default)]
    pub swc_version: Option<String>,
    #[serde(default)]
    pub swc_tag: Option<String>,
    #[serde(default)]
    pub tokens_version: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ManifestComponent {
    pub name: String,
    #[serde(default)]
    pub stage: String,
    #[serde(default)]
    pub source: Option<String>,
    #[serde(default)]
    pub sdd: Option<String>,
    #[serde(default)]
    pub derived: Vec<String>,
    #[serde(default)]
    pub cases: Option<String>,
    #[serde(default)]
    pub spec: Option<String>,
    #[serde(default)]
    pub api_diff: Option<u32>,
}

/// SDD との API 差分の件数。解析できない部品は `—`。
fn api_diff_cell(count: Option<u32>) -> String {
    count.map_or_else(|| "—".to_owned(), |count| format!("{count}"))
}

/// SDD 部品名の表示。宣言がない場合は `—`。
fn sdd_cell(sdd: Option<&str>) -> String {
    match sdd {
        Some(s) if !s.is_empty() => s.to_owned(),
        _ => "—".to_owned(),
    }
}

pub fn read_manifest(root_dir: &Path) -> Result<ConformanceManifest, ConformanceError> {
    read_toml(&root_dir.join("CONFORMANCE.toml"))
}

/// 版数の記録 (`source.toml`, `CONFORMANCE.toml`, 各 spec / cases) の不整合を返す。
///
/// # Errors
///
/// 版数ファイルを読み込めない、パースできない、または版数が数値で構成されない場合
/// `ConformanceError` を返す。
pub fn version_mismatches(root_dir: &Path) -> Result<Vec<String>, ConformanceError> {
    let mut out = Vec::new();
    let source_path = root_dir.join("crates/contixion-design-data/data/source.toml");
    let source_data: toml::Value = read_toml(&source_path)?;
    let spec_ver = source_data
        .get("spec_version")
        .and_then(toml::Value::as_str)
        .ok_or(ConformanceError::MissingTokensVersion { path: source_path })?;
    let manifest = read_manifest(root_dir)?;
    if let Some(m_spec_ver) = &manifest.meta.spec_version
        && m_spec_ver != spec_ver
    {
        out.push(format!(
            "CONFORMANCE.toml の spec_version {m_spec_ver} が source.toml の {spec_ver} と異なる"
        ));
    }
    Ok(out)
}

/// # Errors
///
/// 版数ファイルまたは cases ファイルを読み込めない、もしくはパースできない場合
/// `ConformanceError` を返す。
pub fn generate_conformance_md(root_dir: &Path) -> Result<String, ConformanceError> {
    let manifest = read_manifest(root_dir)?;

    let mut out = String::new();
    out.push_str("# contixion 準拠レポート (CONFORMANCE.md)\n\n");
    if let (Some(spec_ver), Some(dataset_ref)) =
        (&manifest.meta.spec_version, &manifest.meta.dataset_ref)
    {
        let _ = writeln!(out, "- **対象 SDD バージョン**: {spec_ver} ({dataset_ref})");
    } else if let (Some(swc_ver), Some(swc_tag)) =
        (&manifest.meta.swc_version, &manifest.meta.swc_tag)
    {
        let _ = writeln!(out, "- **対象 SWC バージョン**: {swc_ver} ({swc_tag})");
    }
    if let Some(tokens_ver) = &manifest.meta.tokens_version {
        let _ = writeln!(out, "- **対象 Tokens バージョン**: {tokens_ver}\n");
    }
    out.push_str(
        "| コンポーネント | 段階 | SDD | API 差分 | 寸法 | 色 | 挙動 | 外観 | アクセシビリティ | 判定 |\n",
    );
    out.push_str("|---|---|---|---|---|---|---|---|---|---|\n");

    for entry in &manifest.components {
        let file_path = entry
            .cases
            .as_deref()
            .or(entry.spec.as_deref())
            .map(|p| root_dir.join(p));

        if let Some(path) = &file_path
            && path.exists()
        {
            let res = if entry.derived.is_empty() {
                run_spec_conformance(path)?
            } else {
                run_cases_conformance(
                    path,
                    &entry.name,
                    entry.sdd.as_deref().unwrap_or(""),
                    entry.source.as_deref().unwrap_or("sdd"),
                    &entry.derived,
                    root_dir,
                )?
            };

            let status = if res.all_passed {
                "合格"
            } else {
                "不合格"
            };
            let _ = writeln!(
                out,
                "| {} | {} | {} | {} | {}/{} 合格 | {}/{} 合格 | {}/{} 合格 | {}/{} 合格 | {}/{} 合格 | **{}** |",
                res.name,
                entry.stage,
                sdd_cell(entry.sdd.as_deref()),
                api_diff_cell(entry.api_diff),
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
            );
        } else {
            let _ = writeln!(
                out,
                "| {} | {} | {} | {} | - | - | - | - | - | 未実装 |",
                entry.name,
                entry.stage,
                sdd_cell(entry.sdd.as_deref()),
                api_diff_cell(entry.api_diff)
            );
        }
    }

    Ok(out)
}
