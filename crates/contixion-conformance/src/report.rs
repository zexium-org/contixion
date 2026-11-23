//! 準拠結果の集計、版数の整合、`CONFORMANCE.md` の生成。

use std::fmt::Write as _;
use std::path::Path;

use serde::Deserialize;

use crate::accessibility::run_accessibility_tests;
use crate::appearance::run_appearance_tests;
use crate::behavior::run_behavior_tests;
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
struct ConformanceManifest {
    meta: ManifestMeta,
    components: Vec<ManifestComponent>,
}

#[derive(Debug, Deserialize)]
struct ManifestMeta {
    swc_version: String,
    swc_tag: String,
    tokens_version: String,
}

#[derive(Debug, Deserialize)]
struct ManifestComponent {
    name: String,
    version: String,
    stage: String,
    spec: String,
    sdd: Vec<String>,
    #[serde(default)]
    api_diff: Option<u32>,
}

/// SDD との API 差分の件数。解析できない部品は `—`。
fn api_diff_cell(count: Option<u32>) -> String {
    count.map_or_else(|| "—".to_owned(), |count| format!("{count}"))
}

/// SDD 部品名の表示。宣言がない場合は `—`。
fn sdd_cell(names: &[String]) -> String {
    if names.is_empty() {
        "—".to_owned()
    } else {
        names.join(" + ")
    }
}

fn read_manifest(root_dir: &Path) -> Result<ConformanceManifest, ConformanceError> {
    read_toml(&root_dir.join("CONFORMANCE.toml"))
}

fn version_key(version: &str) -> Result<Vec<u32>, ConformanceError> {
    version
        .split('.')
        .map(|part| {
            part.parse()
                .map_err(|_| ConformanceError::InvalidVersion(version.to_owned()))
        })
        .collect()
}

fn oldest_version(versions: &[String]) -> Result<Option<&str>, ConformanceError> {
    let keyed = versions
        .iter()
        .map(|version| version_key(version).map(|key| (key, version.as_str())))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(keyed
        .into_iter()
        .min_by(|left, right| left.0.cmp(&right.0))
        .map(|(_, version)| version))
}

/// 版数の記録 (`source.toml`, `CONFORMANCE.toml`, 各 spec) の不整合を返す。
/// `CONFORMANCE.toml` の SWC 版数は、各 spec の SWC 版数のうち最小のものと一致する。
///
/// # Errors
///
/// 版数ファイルを読み込めない、パースできない、または版数が数値で構成されない場合
/// `ConformanceError` を返す。
pub fn version_mismatches(root_dir: &Path) -> Result<Vec<String>, ConformanceError> {
    let mut out = Vec::new();
    let source_path = root_dir.join("crates/contixion-tokens/data/source.toml");
    let source: toml::Value = read_toml(&source_path)?;
    let tokens = source
        .get("version")
        .and_then(toml::Value::as_str)
        .ok_or(ConformanceError::MissingTokensVersion { path: source_path })?;
    let manifest = read_manifest(root_dir)?;
    if manifest.meta.tokens_version != tokens {
        out.push(format!(
            "CONFORMANCE.toml の tokens_version {} が source.toml の {tokens} と異なる",
            manifest.meta.tokens_version
        ));
    }
    let expected_tag = format!("gen1-{}", manifest.meta.swc_version);
    if manifest.meta.swc_tag != expected_tag {
        out.push(format!(
            "swc_tag {} が {expected_tag} と異なる",
            manifest.meta.swc_tag
        ));
    }
    let mut swc_versions = Vec::new();
    for entry in &manifest.components {
        let path = root_dir.join(&entry.spec);
        if !path.exists() {
            continue;
        }
        let spec: Spec = read_toml(&path)?;
        if spec.meta.tokens_version != tokens {
            out.push(format!(
                "{} の tokens_version {} が {tokens} と異なる",
                entry.spec, spec.meta.tokens_version
            ));
        }
        if spec.meta.swc_version != entry.version {
            out.push(format!(
                "{} の swc_version {} が CONFORMANCE.toml の {} と異なる",
                entry.spec, spec.meta.swc_version, entry.version
            ));
        }
        swc_versions.push(spec.meta.swc_version);
    }
    if let Some(oldest) = oldest_version(&swc_versions)?
        && manifest.meta.swc_version != oldest
    {
        out.push(format!(
            "CONFORMANCE.toml の swc_version {} が spec の最小値 {oldest} と異なる",
            manifest.meta.swc_version
        ));
    }
    Ok(out)
}

/// # Errors
///
/// 版数ファイルまたは spec ファイルを読み込めない、もしくはパースできない場合
/// `ConformanceError` を返す。
pub fn generate_conformance_md(root_dir: &Path) -> Result<String, ConformanceError> {
    let manifest = read_manifest(root_dir)?;

    let mut out = String::new();
    out.push_str("# contixion 準拠レポート (CONFORMANCE.md)\n\n");
    let _ = writeln!(
        out,
        "- **対象 SWC バージョン**: {} ({})",
        manifest.meta.swc_version, manifest.meta.swc_tag
    );
    let _ = write!(
        out,
        "- **対象 Tokens バージョン**: {}\n\n",
        manifest.meta.tokens_version
    );
    out.push_str(
        "| コンポーネント | 段階 | SDD | API 差分 | 寸法 | 色 | 挙動 | 外観 | アクセシビリティ | 判定 |\n",
    );
    out.push_str("|---|---|---|---|---|---|---|---|---|---|\n");

    for entry in &manifest.components {
        let spec_file = root_dir.join(&entry.spec);
        if spec_file.exists() {
            let res = run_spec_conformance(&spec_file)?;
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
                sdd_cell(&entry.sdd),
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
                sdd_cell(&entry.sdd),
                api_diff_cell(entry.api_diff)
            );
        }
    }

    Ok(out)
}
