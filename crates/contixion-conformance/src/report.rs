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
use crate::measure::run_measure_tests;
use crate::schema::Spec;
use crate::token::{run_color_tests, run_dimension_tests, run_dimensions_for_spec};

#[derive(Debug, Clone)]
pub struct ComponentResult {
    pub name: String,
    pub dimensions: (usize, usize),
    pub colors: (usize, usize),
    pub behaviors: (usize, usize),
    pub appearance: (usize, usize),
    pub accessibility: (usize, usize),
    pub unsourced: (usize, usize),
    pub unverified: bool,
    pub all_passed: bool,
}

const fn merge(left: (usize, usize), right: (usize, usize)) -> (usize, usize) {
    (left.0 + right.0, left.1 + right.1)
}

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

    let measured = run_measure_tests(&spec);

    let all_passed = dim_failures.is_empty()
        && col_failures.is_empty()
        && measured.failures.is_empty()
        && beh_failures.is_empty()
        && app_failures.is_empty()
        && a11y_failures.is_empty();

    Ok(ComponentResult {
        name: spec.meta.component,
        dimensions: merge((passed_dim, total_dim), measured.dimensions),
        colors: merge((passed_col, total_col), measured.colors),
        behaviors: (passed_beh, total_beh),
        appearance: (passed_app, total_app),
        accessibility: (passed_a11y, total_a11y),
        unsourced: measured.unsourced,
        unverified: false,
        all_passed,
    })
}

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

    let measured = run_measure_tests(&spec);

    let has_derived_dim = derived.iter().any(|d| d == "dimensions");
    let (passed_dim, total_dim) = if has_derived_dim {
        measured.dimensions
    } else {
        let dim_failures = run_dimensions_for_spec(&spec);
        let total = spec.dimensions.len();
        merge(
            (total.saturating_sub(dim_failures.len()), total),
            measured.dimensions,
        )
    };

    let has_derived_col = derived.iter().any(|d| d == "colors");
    let (passed_col, total_col) = if has_derived_col {
        measured.colors
    } else {
        let col_failures = run_color_tests(&spec);
        let total = spec.colors.len();
        merge(
            (total.saturating_sub(col_failures.len()), total),
            measured.colors,
        )
    };

    let missing_dim = has_derived_dim && measured.dimensions.1 == 0;
    let missing_col = has_derived_col && measured.colors.1 == 0;
    let unverified = missing_dim || missing_col;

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
        && measured.failures.is_empty()
        && app_failures.is_empty()
        && !missing_dim
        && !missing_col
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
        unsourced: measured.unsourced,
        unverified,
        all_passed,
    })
}

#[derive(Debug, Default)]
pub struct BindingSummary {
    pub unverified: Vec<String>,
    pub unsourced_rows: usize,
}

pub fn binding_summary(root_dir: &Path) -> Result<BindingSummary, ConformanceError> {
    let manifest = read_manifest(root_dir)?;
    let mut summary = BindingSummary::default();
    for entry in &manifest.components {
        let Some(path) = entry
            .cases
            .as_deref()
            .map(|cases| root_dir.join(cases))
            .filter(|path| path.exists())
        else {
            continue;
        };
        let result = if entry.derived.is_empty() {
            run_spec_conformance(&path)?
        } else {
            run_cases_conformance(
                &path,
                &entry.name,
                entry.sdd.as_deref().unwrap_or(""),
                entry.source.as_deref().unwrap_or("sdd"),
                &entry.derived,
                root_dir,
            )?
        };
        summary.unsourced_rows += result.unsourced.1;
        if result.unverified {
            summary.unverified.push(result.name);
        }
    }
    Ok(summary)
}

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

fn api_diff_cell(count: Option<u32>) -> String {
    count.map_or_else(|| "—".to_owned(), |count| format!("{count}"))
}

fn count_cell((passed, total): (usize, usize), unverified: bool) -> String {
    if unverified {
        "declared only".to_owned()
    } else {
        format!("{passed}/{total} passed")
    }
}

fn unsourced_cell((passed, total): (usize, usize)) -> String {
    if total == 0 {
        "—".to_owned()
    } else {
        format!("{passed}/{total} pinned")
    }
}

fn sdd_cell(sdd: Option<&str>) -> String {
    match sdd {
        Some(s) if !s.is_empty() => s.to_owned(),
        _ => "—".to_owned(),
    }
}

pub fn read_manifest(root_dir: &Path) -> Result<ConformanceManifest, ConformanceError> {
    read_toml(&root_dir.join("CONFORMANCE.toml"))
}

pub fn version_mismatches(root_dir: &Path) -> Result<Vec<String>, ConformanceError> {
    let mut out = Vec::new();
    let source_path = root_dir.join("crates/contixion-design-data/data/source.toml");
    let source_data: toml::Value = read_toml(&source_path)?;
    let spec_ver = source_data
        .get("spec_version")
        .and_then(toml::Value::as_str)
        .ok_or(ConformanceError::MissingVersion { path: source_path })?;
    let manifest = read_manifest(root_dir)?;
    if let Some(m_spec_ver) = &manifest.meta.spec_version
        && m_spec_ver != spec_ver
    {
        out.push(format!(
            "spec_version {m_spec_ver} in CONFORMANCE.toml differs from {spec_ver} in source.toml"
        ));
    }
    Ok(out)
}

pub fn generate_conformance_md(root_dir: &Path) -> Result<String, ConformanceError> {
    let manifest = read_manifest(root_dir)?;

    let mut out = String::new();
    out.push_str("# contixion conformance report (CONFORMANCE.md)\n\n");
    if let (Some(spec_ver), Some(dataset_ref)) =
        (&manifest.meta.spec_version, &manifest.meta.dataset_ref)
    {
        let _ = writeln!(
            out,
            "- **Target SDD version**: {spec_ver} ({dataset_ref})\n"
        );
    }
    out.push_str(
        "| Component | Stage | SDD | API diff | Dimensions | Colors | Unsourced | Behavior | Appearance | Accessibility | Result |\n",
    );
    out.push_str("|---|---|---|---|---|---|---|---|---|---|---|\n");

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

            let status = if res.all_passed { "PASS" } else { "FAIL" };
            let _ = writeln!(
                out,
                "| {} | {} | {} | {} | {} | {} | {} | {}/{} passed | {}/{} passed | {}/{} passed | **{}** |",
                res.name,
                entry.stage,
                sdd_cell(entry.sdd.as_deref()),
                api_diff_cell(entry.api_diff),
                count_cell(res.dimensions, res.unverified),
                count_cell(res.colors, res.unverified),
                unsourced_cell(res.unsourced),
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
                "| {} | {} | {} | {} | - | - | - | - | - | - | not implemented |",
                entry.name,
                entry.stage,
                sdd_cell(entry.sdd.as_deref()),
                api_diff_cell(entry.api_diff)
            );
        }
    }

    Ok(out)
}

#[cfg(test)]
mod tests {
    use std::error::Error;
    use std::fs;
    use std::path::PathBuf;

    use super::*;

    type TestResult = Result<(), Box<dyn Error>>;

    fn temp_cases(name: &str, content: &str) -> Result<PathBuf, std::io::Error> {
        let dir = std::env::temp_dir().join(format!("contixion_test_{}", std::process::id()));
        fs::create_dir_all(&dir)?;
        let path = dir.join(format!("{name}.toml"));
        fs::write(&path, content)?;
        Ok(path)
    }

    fn workspace_root() -> Result<PathBuf, Box<dyn Error>> {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .ancestors()
            .nth(2)
            .map(PathBuf::from)
            .ok_or_else(|| "cannot locate the workspace root".into())
    }

    fn assert_missing_derived_fails(name: &str, dimension: &str) -> TestResult {
        let cases = temp_cases(
            name,
            r#"[meta]
component = "TestComp"
"#,
        )?;
        let root = workspace_root()?;
        let derived = vec![dimension.to_owned()];
        let res = run_cases_conformance(&cases, "TestComp", "test-comp", "sdd", &derived, &root)?;
        let _ = fs::remove_file(&cases);
        assert!(res.unverified);
        assert!(!res.all_passed);
        Ok(())
    }

    #[test]
    fn missing_derived_dimension_fails_conformance() -> TestResult {
        assert_missing_derived_fails("missing_dim", "dimensions")
    }

    #[test]
    fn missing_derived_color_fails_conformance() -> TestResult {
        assert_missing_derived_fails("missing_col", "colors")
    }
}
