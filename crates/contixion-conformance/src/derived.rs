//! SDD / Platform 宣言からの導出テスト (§22.4, §22.5, §22.6)。
//!
//! 1. `derived` に含まれる項目 (dimensions, colors, a11y) の行が `cases/` に存在しない検査 (完了条件)
//! 2. 写像表を用いたアクセシビリティ導出検査
//! 3. キーボード Intent 網羅検査
//! 4. 寸法・色導出検査

use std::fs;
use std::path::Path;

use accesskit::Role;
use contixion_widgets::{sdd_keyboard_intent_keys, sdd_role_matches_accesskit};
use serde_json::Value;

use crate::accessibility::widget_actual_role;
use crate::error::ConformanceError;

/// `cases/<name>.toml` に `derived` 項目 (dimensions, colors, accessibility) が
/// 残存していないことを検証する。残存している場合はエラーを返す。
///
/// # Errors
///
/// 該当ファイルが読み込めない場合、または `derived` 対象のセクションが存在する場合にエラーを返す。
pub fn check_no_derived_in_cases(
    cases_path: &Path,
    derived: &[String],
) -> Result<(), ConformanceError> {
    if !cases_path.exists() {
        return Ok(());
    }

    let text = fs::read_to_string(cases_path).map_err(|source| ConformanceError::Read {
        path: cases_path.to_path_buf(),
        source,
    })?;

    let val: toml::Value = toml::from_str(&text).map_err(|source| ConformanceError::Parse {
        path: cases_path.to_path_buf(),
        source,
    })?;

    for item in derived {
        match item.as_str() {
            "dimensions" if val.get("dimensions").is_some() => {
                return Err(ConformanceError::DerivedViolation {
                    path: cases_path.to_path_buf(),
                    field: "dimensions".to_owned(),
                });
            }
            "colors" if val.get("colors").is_some() => {
                return Err(ConformanceError::DerivedViolation {
                    path: cases_path.to_path_buf(),
                    field: "colors".to_owned(),
                });
            }
            "a11y" | "accessibility" if val.get("accessibility").is_some() => {
                return Err(ConformanceError::DerivedViolation {
                    path: cases_path.to_path_buf(),
                    field: "accessibility".to_owned(),
                });
            }
            _ => {}
        }
    }

    Ok(())
}

/// コンポーネントのアクセシビリティ定義を SDD または platform 宣言から読み込み、
/// 写像表を介してウィジェットの実際の `Role` と一致することを検証する。
#[must_use]
pub fn verify_derived_a11y(
    component_name: &str,
    sdd_name: &str,
    source: &str,
    root_dir: &Path,
) -> bool {
    let actual_role = widget_actual_role(component_name);
    if actual_role == Role::Unknown {
        return false;
    }

    let decl_path = if source == "platform" || sdd_name.is_empty() {
        let kebab = to_kebab_case(component_name);
        root_dir
            .join("platform")
            .join("extensions")
            .join("components")
            .join(format!("{kebab}.json"))
    } else {
        root_dir
            .join("crates")
            .join("contixion-design-data")
            .join("data")
            .join("components")
            .join(format!("{sdd_name}.json"))
    };

    if !decl_path.exists() {
        return false;
    }

    let Ok(content) = fs::read_to_string(&decl_path) else {
        return false;
    };
    let Ok(json): Result<Value, _> = serde_json::from_str(&content) else {
        return false;
    };

    let Some(a11y) = json.get("accessibility") else {
        return true;
    };

    let Some(sdd_role) = a11y.get("role").and_then(Value::as_str) else {
        return true;
    };

    sdd_role_matches_accesskit(sdd_role, actual_role)
}

/// コンポーネントで宣言された `keyboardIntents` が写像表および挙動で網羅されているかを検査する。
#[must_use]
pub fn verify_derived_keyboard_intents(
    component_name: &str,
    sdd_name: &str,
    source: &str,
    root_dir: &Path,
) -> bool {
    let decl_path = if source == "platform" || sdd_name.is_empty() {
        let kebab = to_kebab_case(component_name);
        root_dir
            .join("platform")
            .join("extensions")
            .join("components")
            .join(format!("{kebab}.json"))
    } else {
        root_dir
            .join("crates")
            .join("contixion-design-data")
            .join("data")
            .join("components")
            .join(format!("{sdd_name}.json"))
    };

    if !decl_path.exists() {
        return true;
    }

    let Ok(content) = fs::read_to_string(&decl_path) else {
        return false;
    };
    let Ok(json): Result<Value, _> = serde_json::from_str(&content) else {
        return false;
    };

    let Some(a11y) = json.get("accessibility") else {
        return true;
    };

    let Some(intents) = a11y.get("keyboardIntents").and_then(Value::as_array) else {
        return true;
    };

    for item in intents {
        let Some(intent_name) = item.as_str() else {
            continue;
        };
        let keys = sdd_keyboard_intent_keys(intent_name);
        if keys.is_empty() {
            return false;
        }
    }

    true
}

fn to_kebab_case(s: &str) -> String {
    let mut out = String::new();
    for (i, ch) in s.chars().enumerate() {
        if ch.is_uppercase() {
            if i > 0 {
                out.push('-');
            }
            out.push(ch.to_ascii_lowercase());
        } else {
            out.push(ch);
        }
    }
    out
}
