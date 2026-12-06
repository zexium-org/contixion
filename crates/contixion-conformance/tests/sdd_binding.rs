//! SDD との結び付きの検査。寸法・色が SDD に照合されない部品の増加、SDD に根拠のない固定値の増加、
//! ウィジェットへの定数の直書きを禁止する。上限は減ったときだけ下げる (SD4 の `MAX_UNCOMPARED_RECIPES` と同じ運用)。

use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};

use contixion_conformance::binding_summary;

type TestResult = Result<(), Box<dyn Error>>;

/// `derived` 宣言のみで、測定行に照合されていない部品数の上限。
const MAX_UNVERIFIED_DERIVED: usize = 0;
/// SDD に根拠がない測定行数の上限。
const MAX_UNSOURCED_ROWS: usize = 19;
/// 測定行が参照しない SDD 部品トークン数の上限。
const MAX_UNCOVERED_SDD_TOKENS: usize = 17;

/// 数値の直書きを許す定数。SDD に根拠がなく、`cases/` の `unsourced` 行で値を固定している。
const ALLOWED_CONSTS: [(&str, &[&str]); 9] = [
    (
        "bottom_navigation_android.rs",
        &[
            "BAR_HEIGHT",
            "INDICATOR_SIZE",
            "ICON_SIZE",
            "LABEL_SIZE",
            "ITEM_GAP",
            "SELECTED_ALPHA",
            "BADGE_SIZE",
            "SIDE_PADDING",
        ],
    ),
    ("coach_indicator.rs", &[]),
    ("color_control.rs", &["BORDER_WIDTH"]),
    ("field.rs", &[]),
    ("floating_action_button.rs", &["DIAMETER", "ICON_SIZE"]),
    ("form_item.rs", &[]),
    (
        "in_field_progress_circle.rs",
        &["DOT_COUNT", "INDETERMINATE_SWEEP"],
    ),
    ("opacity_checkerboard.rs", &[]),
    (
        "scroll_zoom_bar.rs",
        &["THICKNESS", "KEY_STEP", "MIN_EXTENT"],
    ),
];

/// トークン宣言を持つ部品。測定行がその全トークンを参照することを求める。
const TOKEN_COMPONENTS: [&str; 7] = [
    "coach-indicator",
    "color-control",
    "field",
    "floating-action-button",
    "form-item",
    "in-field-progress-circle",
    "opacity-checkerboard",
];

fn root() -> Result<PathBuf, Box<dyn Error>> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .ok_or("ワークスペースの root が存在しません")?;
    Ok(root.to_path_buf())
}

#[test]
fn unverified_derived_components_do_not_grow() -> TestResult {
    let summary = binding_summary(&root()?)?;
    assert!(
        summary.unverified.len() == MAX_UNVERIFIED_DERIVED,
        "照合されない derived 部品が増加 ({}): {:?}",
        summary.unverified.len(),
        summary.unverified
    );
    Ok(())
}

#[test]
fn unsourced_rows_do_not_grow() -> TestResult {
    let summary = binding_summary(&root()?)?;
    assert!(
        summary.unsourced_rows <= MAX_UNSOURCED_ROWS,
        "SDD に根拠のない測定行が増加: {}",
        summary.unsourced_rows
    );
    Ok(())
}

/// 定数の直書き (`const`、`pick([数値..])`、`=> 数値`) を、許可表にあるものを除いて禁止する。
#[test]
fn widgets_hold_no_unlisted_literals() -> TestResult {
    let dir = root()?.join("crates/contixion-widgets/src");
    let mut violations = Vec::new();
    for (file, allowed) in ALLOWED_CONSTS {
        let text = fs::read_to_string(dir.join(file))?;
        for line in text.lines().map(str::trim) {
            if let Some(rest) = line
                .strip_prefix("const ")
                .filter(|rest| !rest.starts_with("fn "))
            {
                let name = rest.split(':').next().unwrap_or("");
                if !allowed.contains(&name) {
                    violations.push(format!("{file}: 未許可の定数 {name}"));
                }
            }
            if line.contains("pick([") && line.chars().any(|c| c.is_ascii_digit()) {
                violations.push(format!("{file}: pick に数値 {line}"));
            }
            if line
                .split("=>")
                .nth(1)
                .is_some_and(|rhs| rhs.trim_start().starts_with(|c: char| c.is_ascii_digit()))
            {
                violations.push(format!("{file}: 分岐の数値 {line}"));
            }
        }
    }
    assert!(violations.is_empty(), "{violations:#?}");
    Ok(())
}

/// SDD の部品トークンのうち、測定行 (`token` / `opacity`) が参照しないものの数を上限で抑える。
#[test]
fn sdd_component_tokens_are_covered() -> TestResult {
    let root = root()?;
    let mut uncovered = Vec::new();
    for name in TOKEN_COMPONENTS {
        let declared = root.join(format!(
            "third_party/spectrum-design-data/packages/tokens/src/{name}.json"
        ));
        let tokens: serde_json::Map<String, serde_json::Value> =
            serde_json::from_str(&fs::read_to_string(declared)?)?;
        let cases = fs::read_to_string(root.join(format!("cases/{name}.toml")))?;
        uncovered.extend(
            tokens
                .keys()
                .filter(|key| !key.starts_with('$') && !cases.contains(&format!("\"{key}\"")))
                .cloned(),
        );
    }
    assert!(
        uncovered.len() <= MAX_UNCOVERED_SDD_TOKENS,
        "測定行が参照しない SDD トークンが増加 ({}): {uncovered:?}",
        uncovered.len()
    );
    Ok(())
}
