//! 全コンポーネントの仕様表準拠、版数の整合、`CONFORMANCE.md` の生成。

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
        .ok_or("ワークスペースの root が存在しません")?;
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
        .ok_or("CONFORMANCE.toml に components がありません")?;

    for case_name in cases {
        let cases_path = root.join("cases").join(case_name);
        assert!(
            cases_path.exists(),
            "case ファイルが存在しません: {}",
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
            "コンポーネント {} の準拠テストが失敗しました: {:?}",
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

/// SD3 完了条件検査: `derived` に含まれる項目 (dimensions, colors, a11y) が
/// `cases/` の各ファイルに存在しないことを全件検証する。
#[test]
fn no_derived_sections_in_cases() -> TestResult {
    let root = root()?;
    let manifest_text = fs::read_to_string(root.join("CONFORMANCE.toml"))?;
    let manifest: toml::Value = toml::from_str(&manifest_text)?;
    let components = manifest
        .get("components")
        .and_then(toml::Value::as_array)
        .ok_or("CONFORMANCE.toml に components がありません")?;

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

/// 全 W1 コンポーネントの準拠テスト。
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

/// 全 W2 コンポーネントの準拠テスト。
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

/// 全 W3 コンポーネントの準拠テスト。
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

/// 全 W4 コンポーネントの準拠テスト。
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

/// 全 W5 コンポーネントの準拠テスト。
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

/// M1 の部品の準拠テスト。
#[test]
fn m1_components_conformance() -> TestResult {
    assert_cases_conformance(&["scroll-view.toml", "scroll-bar.toml"])
}

/// M3 の選択とグループの準拠テスト。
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

/// M4 のメニューの準拠テスト。
#[test]
fn m4_components_conformance() -> TestResult {
    assert_cases_conformance(&[
        "menu.toml",
        "context-menu.toml",
        "action-menu.toml",
        "menu-bar.toml",
    ])
}

/// M6 の範囲スライダーの準拠テスト。
#[test]
fn m6_components_conformance() -> TestResult {
    assert_cases_conformance(&["range-slider.toml"])
}

/// M7 の Meter と `LevelMeter` の準拠テスト。
#[test]
fn m7_components_conformance() -> TestResult {
    assert_cases_conformance(&["meter.toml", "level-meter.toml"])
}

/// M8 の Dropzone の準拠テスト。
#[test]
fn m8_dropzone_conformance() -> TestResult {
    assert_cases_conformance(&["dropzone.toml"])
}

/// M9 の拡張コンポーネントの準拠テスト。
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

/// M9 第 2 弾の 4 部品 (`Asset`, `Disclosure`, `NotificationBadge`, `SelectBoxGroup`) の準拠テスト。
#[test]
fn m9_phase2_components_conformance() -> TestResult {
    assert_cases_conformance(&[
        "asset.toml",
        "disclosure.toml",
        "notification-badge.toml",
        "select-box-group.toml",
    ])
}

/// Extended のうち、`lib.rs` へ配線した 5 部品の準拠テスト。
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

/// SDD 4.6 の部品のうち、`lib.rs` へ配線した 14 部品の準拠テスト。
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

/// SDD の「表示」の部品のうち、`lib.rs` へ配線した 12 部品の準拠テスト。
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

/// SDD の「ダイアログ・パネル」の部品のうち、`lib.rs` へ配線した 4 部品の準拠テスト。
#[test]
fn dialog_panel_components_conformance() -> TestResult {
    assert_cases_conformance(&[
        "takeover-dialog.toml",
        "standard-panel.toml",
        "bar-panel.toml",
        "stack-item.toml",
    ])
}

/// SDD の「その他」の部品のうち、`lib.rs` へ配線した 9 部品の準拠テスト。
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

/// 比較対象外の recipe 部品数の上限 (SD4: 増加を禁止する)。
/// spectrum-design-data の更新で recipe が 60 件になり (比較済み 6 件)、上限を 54 に再設定し、12 部品の比較で 48 に下げた。
/// 4.12.0 で recipe が 75 件になり (比較済み 12 件)、上限を 63 に再設定した。
/// 4.18.0 では 20 部品の比較へ拡張し、上限を 55 に下げた。
/// 4.28.1 で recipe が 77 件になり、action-bar と avatar-group の比較を追加して上限 55 を維持した。
const MAX_UNCOMPARED_RECIPES: usize = 55;

/// SD4 完了条件: scene 比較の全行が許容差内。
#[test]
fn scene_matches_sdd() -> TestResult {
    let report = run_scene_comparison(&root()?)?;
    assert!(
        report.missing.is_empty(),
        "scene 未取得: {:?}",
        report.missing
    );
    assert!(
        report
            .unsupported
            .iter()
            .all(|row| row.starts_with("swatch-xs-")),
        "比較不能の行: {:?}",
        report.unsupported
    );
    assert!(
        report.differences.is_empty(),
        "scene 差分:\n{}",
        report.differences.join("\n")
    );
    assert!(
        report.uncompared.len() <= MAX_UNCOMPARED_RECIPES,
        "比較対象外の recipe 部品が増加: {:?}",
        report.uncompared
    );
    Ok(())
}
