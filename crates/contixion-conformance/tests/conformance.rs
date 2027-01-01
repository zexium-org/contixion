use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};

use contixion_conformance::{
    check_no_derived_in_cases, generate_conformance_md, run_cases_conformance,
    run_scene_comparison, version_mismatches,
};

type TestResult = Result<(), Box<dyn Error>>;

fn root() -> Result<PathBuf, Box<dyn Error>> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .ok_or("workspace root not found")?;
    Ok(root.to_path_buf())
}

fn str_field<'a>(comp: &'a toml::Value, key: &str, default: &'a str) -> &'a str {
    comp.get(key)
        .and_then(toml::Value::as_str)
        .unwrap_or(default)
}

fn derived_of(comp: &toml::Value) -> Vec<String> {
    comp.get("derived")
        .and_then(toml::Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(toml::Value::as_str)
        .map(str::to_owned)
        .collect()
}

fn assert_cases_conformance(cases: &[&str]) -> TestResult {
    let root = root()?;
    let manifest_text = fs::read_to_string(root.join("CONFORMANCE.toml"))?;
    let manifest: toml::Value = toml::from_str(&manifest_text)?;
    let components = manifest
        .get("components")
        .and_then(toml::Value::as_array)
        .ok_or("CONFORMANCE.toml has no components")?;

    for case_name in cases {
        let cases_path = root.join("cases").join(case_name);
        assert!(
            cases_path.exists(),
            "case file does not exist: {}",
            cases_path.display()
        );

        let target_case_path = format!("cases/{case_name}");
        let target_suffix = format!("/{case_name}");
        let matching = components.iter().find(|c| {
            c.get("cases")
                .and_then(toml::Value::as_str)
                .is_some_and(|cp| cp == target_case_path || cp.ends_with(&target_suffix))
        });

        let (name, sdd, source, derived) = matching.map_or_else(
            || {
                (
                    "",
                    "",
                    "sdd",
                    ["api", "dimensions", "colors", "a11y"]
                        .map(str::to_owned)
                        .to_vec(),
                )
            },
            |comp| {
                (
                    str_field(comp, "name", ""),
                    str_field(comp, "sdd", ""),
                    str_field(comp, "source", "sdd"),
                    derived_of(comp),
                )
            },
        );

        let res = run_cases_conformance(&cases_path, name, sdd, source, &derived, &root)?;
        assert!(
            res.all_passed,
            "conformance test failed for component {}: {:?}",
            res.name, res
        );
    }
    Ok(())
}

#[test]
fn versions_match_source() -> TestResult {
    assert_eq!(version_mismatches(&root()?)?, Vec::<String>::new());
    Ok(())
}

#[test]
fn no_derived_sections_in_cases() -> TestResult {
    let root = root()?;
    let manifest_text = fs::read_to_string(root.join("CONFORMANCE.toml"))?;
    let manifest: toml::Value = toml::from_str(&manifest_text)?;
    let components = manifest
        .get("components")
        .and_then(toml::Value::as_array)
        .ok_or("CONFORMANCE.toml has no components")?;

    for comp in components {
        let Some(cases_path_str) = comp.get("cases").and_then(toml::Value::as_str) else {
            continue;
        };
        let cases_path = root.join(cases_path_str);
        if !cases_path.exists() {
            continue;
        }
        check_no_derived_in_cases(&cases_path, &derived_of(comp))?;
    }
    Ok(())
}

#[test]
fn w1_components_conformance() -> TestResult {
    assert_cases_conformance(&[
        "button.toml",
        "action-button.toml",
        "icon.toml",
        "divider.toml",
        "link.toml",
        "status-light.toml",
        "badge.toml",
        "progress-bar.toml",
        "progress-circle.toml",
    ])
}

#[test]
fn w2_components_conformance() -> TestResult {
    assert_cases_conformance(&[
        "checkbox.toml",
        "radio.toml",
        "switch.toml",
        "slider.toml",
        "textfield.toml",
        "search.toml",
        "number-field.toml",
        "field-label.toml",
        "help-text.toml",
    ])
}

#[test]
fn w3_components_conformance() -> TestResult {
    assert_cases_conformance(&[
        "overlay.toml",
        "popover.toml",
        "tooltip.toml",
        "menu.toml",
        "picker.toml",
        "combobox.toml",
        "dialog.toml",
        "toast.toml",
        "tray.toml",
    ])
}

#[test]
fn w4_components_conformance() -> TestResult {
    assert_cases_conformance(&[
        "accordion.toml",
        "avatar.toml",
        "breadcrumbs.toml",
        "card.toml",
        "sidenav.toml",
        "split-view.toml",
        "table.toml",
        "tabs.toml",
        "top-nav.toml",
    ])
}

#[test]
fn w5_components_conformance() -> TestResult {
    assert_cases_conformance(&[
        "color-area.toml",
        "color-slider.toml",
        "color-wheel.toml",
        "color-field.toml",
        "swatch.toml",
        "swatch-group.toml",
    ])
}

#[test]
fn m1_components_conformance() -> TestResult {
    assert_cases_conformance(&["scroll-view.toml", "scroll-bar.toml"])
}

#[test]
fn m3_components_conformance() -> TestResult {
    assert_cases_conformance(&[
        "action-group.toml",
        "button-group.toml",
        "toggle-button-group.toml",
        "action-button-group.toml",
        "action-bar.toml",
        "close-button.toml",
    ])
}

#[test]
fn m4_components_conformance() -> TestResult {
    assert_cases_conformance(&[
        "menu.toml",
        "context-menu.toml",
        "action-menu.toml",
        "menu-bar.toml",
    ])
}

#[test]
fn m6_components_conformance() -> TestResult {
    assert_cases_conformance(&["range-slider.toml"])
}

#[test]
fn m7_components_conformance() -> TestResult {
    assert_cases_conformance(&["meter.toml", "level-meter.toml"])
}

#[test]
fn m8_dropzone_conformance() -> TestResult {
    assert_cases_conformance(&["dropzone.toml"])
}

#[test]
fn m9_components_conformance() -> TestResult {
    assert_cases_conformance(&[
        "alert-banner.toml",
        "alert-dialog.toml",
        "underlay.toml",
        "modal.toml",
        "contextual-help.toml",
        "field-group.toml",
        "tags.toml",
        "infield-button.toml",
        "clear-button.toml",
        "picker-button.toml",
    ])
}

#[test]
fn m9_phase2_components_conformance() -> TestResult {
    assert_cases_conformance(&[
        "asset.toml",
        "disclosure.toml",
        "notification-badge.toml",
        "select-box-group.toml",
    ])
}

#[test]
fn extended_components_conformance() -> TestResult {
    assert_cases_conformance(&[
        "coachmark.toml",
        "color-handle.toml",
        "color-loupe.toml",
        "illustrated-message.toml",
        "thumbnail.toml",
    ])
}

#[test]
fn sdd_4_6_components_conformance() -> TestResult {
    assert_cases_conformance(&[
        "calendar.toml",
        "single-calendar.toml",
        "double-calendar.toml",
        "triple-calendar.toml",
        "checkbox-group.toml",
        "date-field.toml",
        "date-picker.toml",
        "radio-group.toml",
        "rating.toml",
        "segmented-control.toml",
        "select-box.toml",
        "tag-field.toml",
        "text-area.toml",
        "time-field.toml",
    ])
}

#[test]
fn display_components_conformance() -> TestResult {
    assert_cases_conformance(&[
        "in-line-alert.toml",
        "avatar-group.toml",
        "user-card.toml",
        "collection-card.toml",
        "card-horizontal.toml",
        "tag-group.toml",
        "steplist.toml",
        "heading.toml",
        "body.toml",
        "title.toml",
        "code.toml",
        "detail.toml",
    ])
}

#[test]
fn dialog_panel_components_conformance() -> TestResult {
    assert_cases_conformance(&[
        "takeover-dialog.toml",
        "standard-panel.toml",
        "bar-panel.toml",
        "stack-item.toml",
    ])
}

#[test]
fn misc_components_conformance() -> TestResult {
    assert_cases_conformance(&[
        "floating-action-button.toml",
        "bottom-navigation-android.toml",
        "coach-indicator.toml",
        "color-control.toml",
        "field.toml",
        "form-item.toml",
        "in-field-progress-circle.toml",
        "opacity-checkerboard.toml",
        "scroll-zoom-bar.toml",
    ])
}

#[test]
fn generate_conformance_file() -> TestResult {
    let root = root()?;
    let md = generate_conformance_md(&root)?;
    fs::write(root.join("CONFORMANCE.md"), md)?;
    Ok(())
}

/// SD4: upper bound on uncompared recipe components. Never raise it for the same SDD version.
const MAX_UNCOMPARED_RECIPES: usize = 55;

#[test]
fn scene_matches_sdd() -> TestResult {
    let report = run_scene_comparison(&root()?)?;
    assert!(
        report.missing.is_empty(),
        "missing scenes: {:?}",
        report.missing
    );
    assert!(
        report
            .unsupported
            .iter()
            .all(|row| row.starts_with("swatch-xs-")),
        "rows that could not be compared: {:?}",
        report.unsupported
    );
    assert!(
        report.differences.is_empty(),
        "scene differences:\n{}",
        report.differences.join("\n")
    );
    assert!(
        report.uncompared.len() <= MAX_UNCOMPARED_RECIPES,
        "uncompared recipe components increased: {:?}",
        report.uncompared
    );
    Ok(())
}
