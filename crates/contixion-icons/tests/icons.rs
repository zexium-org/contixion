use contixion_icons::{IconName, data, icon_by_name};

#[test]
fn count_matches_svg_files() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("data/workflow");
    let files = std::fs::read_dir(dir)
        .unwrap()
        .filter(|e| {
            e.as_ref()
                .unwrap()
                .path()
                .extension()
                .is_some_and(|x| x == "svg")
        })
        .count();
    assert_eq!(IconName::ALL.len(), files);
}

#[test]
fn names_are_sorted_and_unique() {
    let names: Vec<_> = IconName::ALL.iter().map(|n| n.as_str()).collect();
    assert!(names.windows(2).all(|w| w[0] < w[1]));
}

#[test]
fn lookup_round_trips() {
    for n in IconName::ALL {
        assert_eq!(icon_by_name(n.as_str()), Some(n));
    }
    assert_eq!(icon_by_name("NoSuchIcon"), None);
}

#[test]
fn view_box_is_20() {
    for n in IconName::ALL {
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
