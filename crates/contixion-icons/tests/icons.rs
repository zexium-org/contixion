use contixion_icons::{IconName, data, icon_by_name};

const UI_NAMES: [&str; 11] = [
    "UiAdd",
    "UiArrow",
    "UiAsterisk",
    "UiCheckmark",
    "UiChevron",
    "UiCornerTriangle",
    "UiCross",
    "UiDash",
    "UiDragHandle",
    "UiGripper",
    "UiLinkOut",
];

fn is_ui(name: IconName) -> bool {
    name.as_str().starts_with("Ui")
}

fn count_in(relative: &str, key: &str) -> Result<usize, Box<dyn std::error::Error>> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(relative);
    let value: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(path)?)?;
    Ok(value
        .get(key)
        .and_then(serde_json::Value::as_object)
        .map_or(0, serde_json::Map::len))
}

#[test]
fn count_matches_svg_files_and_ui_icons() -> Result<(), Box<dyn std::error::Error>> {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("data/workflow");
    let mut files = 0;
    for entry in std::fs::read_dir(dir)? {
        files += usize::from(entry?.path().extension().is_some_and(|x| x == "svg"));
    }
    let ui = count_in(
        "../../third_party/spectrum-design-data/packages/design-data/icons/ui.json",
        "icons",
    )?;
    assert_eq!(ui, UI_NAMES.len());
    assert_eq!(IconName::ALL.len(), files + ui);
    Ok(())
}

#[test]
fn names_are_sorted_and_unique() {
    let names: Vec<_> = IconName::ALL.iter().map(|n| n.as_str()).collect();
    assert!(names.windows(2).all(|w| matches!(w, [a, b] if a < b)));
}

#[test]
fn lookup_round_trips() {
    for n in IconName::ALL {
        assert_eq!(icon_by_name(n.as_str()), Some(n));
    }
    assert_eq!(icon_by_name("NoSuchIcon"), None);
}

#[test]
fn every_ui_icon_is_enumerated() {
    for name in UI_NAMES {
        let icon = icon_by_name(name);
        assert!(icon.is_some_and(is_ui), "{name}");
    }
    assert_eq!(
        IconName::ALL.iter().filter(|n| is_ui(**n)).count(),
        UI_NAMES.len()
    );
}

#[test]
fn ui_icons_have_geometry() {
    for n in IconName::ALL.iter().copied().filter(|n| is_ui(*n)) {
        let d = data(n);
        assert!(d.view_box[0] > 0.0 && d.view_box[1] > 0.0, "{n:?}");
        assert!(!d.layers.is_empty(), "{n:?}");
        assert!(
            d.layers
                .iter()
                .all(|l| !l.d.is_empty() && l.opacity > 0.0 && l.opacity <= 1.0),
            "{n:?}"
        );
    }
}

#[test]
fn workflow_view_box_is_20() {
    for n in IconName::ALL.iter().copied().filter(|n| !is_ui(*n)) {
        let d = data(n);
        assert!(
            (d.view_box[0] - 20.0).abs() < 0.001 && (d.view_box[1] - 20.0).abs() < 0.001,
            "{n:?}"
        );
        assert!(!d.layers.is_empty(), "{n:?}");
        assert!(
            d.layers.iter().all(|l| l.opacity > 0.0 && l.opacity <= 1.0),
            "{n:?}"
        );
    }
}
