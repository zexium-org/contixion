use super::*;
use contixion::item::POPUP;
use contixion::widget::{SlotKey, WidgetId};

#[test]
fn id_round_trips_every_slot() {
    for (ordinal, &slot) in Slot::ALL.iter().enumerate() {
        assert_eq!(slot as usize, ordinal);
        for item in [None, Some(0), Some(POPUP + 205)] {
            let id = WidgetId::from_tag(WidgetId::new(slot, item).tag()).unwrap();
            assert_eq!((id.slot(), id.item()), (Some(slot), item));
        }
    }
}

#[test]
fn widget_internal_parts_are_not_host_tags() {
    assert_eq!(WidgetId::from_tag(5), None);
}

/// Scans public `*State` types in the sources and requires an exact match with the registry.
#[test]
fn registry_covers_every_public_state() {
    use std::collections::BTreeSet;
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join("crates");
    let mut found = BTreeSet::new();
    let mut stack: Vec<std::path::PathBuf> = std::fs::read_dir(&root)
        .expect("crates dir")
        .filter_map(|entry| entry.ok().map(|e| e.path().join("src")))
        .filter(|path| path.is_dir())
        .collect();
    while let Some(dir) = stack.pop() {
        for entry in std::fs::read_dir(&dir).expect("src dir") {
            let path = entry.expect("entry").path();
            if path.is_dir() {
                stack.push(path);
            } else if path.extension().is_some_and(|e| e == "rs") {
                let text = std::fs::read_to_string(&path).expect("read rs");
                for (index, _) in text.match_indices("pub struct ") {
                    let rest = &text[index + "pub struct ".len()..];
                    let name: String = rest
                        .chars()
                        .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                        .collect();
                    if name.ends_with("State") {
                        found.insert(name);
                    }
                }
            }
        }
    }
    let registered: BTreeSet<&str> = registry::REGISTRY.iter().map(|e| e.name).collect();
    assert_eq!(
        registered.len(),
        registry::REGISTRY.len(),
        "duplicate registry entry"
    );
    let missing: Vec<&String> = found
        .iter()
        .filter(|name| !registered.contains(name.as_str()))
        .collect();
    assert!(
        missing.is_empty(),
        "State missing from the registry: {missing:?}"
    );
    let stale: Vec<&&str> = registered
        .iter()
        .filter(|name| !found.contains(**name))
        .collect();
    assert!(
        stale.is_empty(),
        "registry lists a nonexistent State: {stale:?}"
    );
    assert_eq!(registry::REGISTRY.len(), 112);
    let todo = registry::REGISTRY.iter().filter(|e| !e.shown).count();
    assert_eq!(todo, 0, "unlisted TODOs remain");
    for category in Category::ALL {
        let (shown, total) = counts(category);
        assert!(shown <= total && total > 0, "{}", category.label());
    }
}

#[test]
fn search_matches_substring_case_insensitively() {
    assert!(matches("Button", ""));
    assert!(matches("Button", "but"));
    assert!(matches("ActionButton", "BUTTON"));
    assert!(!matches("Button", "slider"));
}

#[test]
fn card_categories_resolve_through_registry() {
    assert_eq!(category_of_card("Button"), Category::Actions);
    assert_eq!(category_of_card("TextArea"), Category::Inputs);
    assert_eq!(category_of_card("ToggleButtonGroup"), Category::Actions);
    assert_eq!(category_of_card("VirtualTable"), Category::Collections);
    assert_eq!(category_of_card("Icon"), Category::Typography);
}

#[test]
fn slice3_form_components_are_shown() {
    for name in [
        "CalendarState",
        "DateFieldState",
        "DatePickerState",
        "TimeFieldState",
        "CheckboxGroupState",
        "RadioGroupState",
        "RatingState",
        "SegmentedControlState",
        "SelectBoxState",
        "SelectBoxGroupState",
        "TagFieldState",
        "TagsState",
        "TagGroupState",
        "TextAreaState",
        "TextInputState",
        "FieldGroupState",
        "FormItemState",
        "FieldState",
        "InfieldButtonState",
        "InFieldProgressCircleState",
        "DisclosureState",
    ] {
        assert!(
            registry::REGISTRY
                .iter()
                .any(|entry| entry.name == name && entry.shown),
            "{name} is not shown"
        );
    }
    // SegmentedField is not a `*State`, so it is outside the registry but shown under Inputs.
    assert_eq!(category_of_card("SegmentedField"), Category::Inputs);
    assert_eq!(category_of_card("TextArea"), Category::Inputs);
    assert_eq!(category_of_card("Calendar"), Category::Collections);
    assert_eq!(category_of_card("Disclosure"), Category::Navigation);
}
