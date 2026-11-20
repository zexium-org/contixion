//! 全コンポーネントの仕様表準拠、版数の整合、`CONFORMANCE.md` の生成。

use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};

use contixion_conformance::{
    check_dimensions, generate_conformance_md, run_spec_conformance, version_mismatches,
};

type TestResult = Result<(), Box<dyn Error>>;

fn root() -> Result<PathBuf, Box<dyn Error>> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .ok_or("ワークスペースの root が存在しません")?;
    Ok(root.to_path_buf())
}

fn assert_conformance(specs: &[&str]) -> TestResult {
    let root = root()?;
    for spec_name in specs {
        let spec_path = root.join("spec").join(spec_name);
        assert!(
            spec_path.exists(),
            "spec が存在しません: {}",
            spec_path.display()
        );
        let res = run_spec_conformance(&spec_path)?;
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

#[test]
fn button_dimensions() -> TestResult {
    let spec_path = root()?.join("spec").join("button.toml");
    if spec_path.exists() {
        check_dimensions(&spec_path)?;
    }
    Ok(())
}

/// 全 W1 コンポーネントの 5 項目準拠テスト。
#[test]
fn w1_components_conformance() -> TestResult {
    assert_conformance(&[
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

/// 全 W2 コンポーネントの 5 項目準拠テスト。
#[test]
fn w2_components_conformance() -> TestResult {
    assert_conformance(&[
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

/// 全 W3 コンポーネントの 5 項目準拠テスト。
#[test]
fn w3_components_conformance() -> TestResult {
    assert_conformance(&[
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

/// 全 W4 コンポーネントの 5 項目準拠テスト。
#[test]
fn w4_components_conformance() -> TestResult {
    assert_conformance(&[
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

/// 全 W5 コンポーネントの 5 項目準拠テスト。
#[test]
fn w5_components_conformance() -> TestResult {
    assert_conformance(&[
        "color-area.toml",
        "color-slider.toml",
        "color-wheel.toml",
        "color-field.toml",
        "swatch.toml",
        "swatch-group.toml",
    ])
}

/// M1 の `NeoUtl` 部品の 5 項目準拠テスト。
#[test]
fn m1_components_conformance() -> TestResult {
    assert_conformance(&["scroll-view.toml", "scroll-bar.toml"])
}

/// M3 の選択とグループの 5 項目準拠テスト。
#[test]
fn m3_components_conformance() -> TestResult {
    assert_conformance(&[
        "action-group.toml",
        "button-group.toml",
        "toggle-button-group.toml",
        "action-button-group.toml",
        "action-bar.toml",
        "close-button.toml",
    ])
}

/// M4 のメニューの 5 項目準拠テスト。
#[test]
fn m4_components_conformance() -> TestResult {
    assert_conformance(&[
        "menu.toml",
        "context-menu.toml",
        "action-menu.toml",
        "menu-bar.toml",
    ])
}

/// M6 の範囲スライダーの 5 項目準拠テスト。
#[test]
fn m6_components_conformance() -> TestResult {
    assert_conformance(&["range-slider.toml"])
}

/// M7 の Meter と `LevelMeter` の 5 項目準拠テスト。
#[test]
fn m7_components_conformance() -> TestResult {
    assert_conformance(&["meter.toml", "level-meter.toml"])
}

/// M8 の Dropzone の 5 項目準拠テスト。
#[test]
fn m8_dropzone_conformance() -> TestResult {
    assert_conformance(&["dropzone.toml"])
}

/// M9 の拡張コンポーネントの 5 項目準拠テスト。
#[test]
fn m9_components_conformance() -> TestResult {
    assert_conformance(&[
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
fn generate_conformance_file() -> TestResult {
    let root = root()?;
    let md = generate_conformance_md(&root)?;
    fs::write(root.join("CONFORMANCE.md"), md)?;
    Ok(())
}
