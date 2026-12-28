use accesskit::Role;
use contixion_core::Reducer;
use contixion_widgets::tokens::{Scale, Theme};
use contixion_widgets::{
    ComboboxState, IconName, InfieldButton, InfieldButtonAction, InfieldButtonKind,
    InfieldButtonState, NumberFieldState, PickerState, SearchState, SelectBoxGroup,
    SelectBoxGroupAction, SelectBoxGroupState, SelectBoxItem, SelectBoxMode, Size, Tags,
    TagsAction, TagsState, View,
};
use contixion_widgets_extras::{
    Asset, AssetAction, AssetKind, AssetState, Disclosure, DisclosureAction, DisclosureState,
    NotificationBadge, NotificationBadgeAction, NotificationBadgeState, NotificationBadgeVariant,
};

const SCALES: [Scale; 2] = [Scale::Desktop, Scale::Mobile];

fn run<R: Reducer>(
    reducer: &mut R,
    state: &mut R::State,
    actions: impl IntoIterator<Item = R::Action>,
) {
    for action in actions {
        let _ = reducer.reduce(state, action);
    }
}

fn tags(fixed: &[usize]) -> TagsState {
    ["a", "b", "c"]
        .into_iter()
        .enumerate()
        .fold(TagsState::new(), |state, (i, label)| {
            state.with_item(label, !fixed.contains(&i))
        })
}

fn labels(state: &TagsState) -> String {
    state
        .items
        .iter()
        .map(|item| item.label.as_str())
        .collect::<Vec<_>>()
        .join(",")
}

#[test]
fn tags_delete_until_empty_clears_focus() {
    let mut state = tags(&[]);
    run(
        &mut Tags,
        &mut state,
        [
            TagsAction::SetFocused(Some(0)),
            TagsAction::DeleteFocused,
            TagsAction::DeleteFocused,
            TagsAction::DeleteFocused,
        ],
    );
    assert_eq!(labels(&state), "");
    assert_eq!(state.focused(), None);
}

#[test]
fn tags_view_node_counts() {
    let state = tags(&[2]);
    for scale in SCALES {
        for size in [Size::S, Size::M, Size::L, Size::XL] {
            let count = state
                .clone()
                .with_size(size)
                .view(Theme::Light, scale)
                .node_count();
            assert_eq!(count, 1 + 3 * 2 + 2, "{scale:?}/{size:?}");
        }
        let mut focused = state.clone();
        run(&mut Tags, &mut focused, [TagsAction::SetFocused(Some(0))]);
        assert_eq!(
            focused.view(Theme::Light, scale).node_count(),
            state.view(Theme::Light, scale).node_count()
        );
    }
    assert_eq!(state.role(), Role::List);
}

#[test]
fn infield_button_reducer_table() {
    use InfieldButtonAction::{Click, SetActive, SetDisabled, SetFocused, SetHovered};
    /// (名前, 操作列, `hovered`, `focused`, `active`, `disabled`)
    type Case = (
        &'static str,
        Vec<InfieldButtonAction>,
        bool,
        bool,
        bool,
        bool,
    );
    let cases: [Case; 6] = [
        ("initial", vec![], false, false, false, false),
        ("hover", vec![SetHovered(true)], true, false, false, false),
        ("click keeps state", vec![Click], false, false, false, false),
        (
            "disabled rejects",
            vec![SetDisabled(true), SetHovered(true)],
            false,
            false,
            false,
            true,
        ),
        (
            "disabling clears",
            vec![
                SetHovered(true),
                SetFocused(true),
                SetActive(true),
                SetDisabled(true),
            ],
            false,
            false,
            false,
            true,
        ),
        (
            "re-enabled accepts",
            vec![SetDisabled(true), SetDisabled(false), SetActive(true)],
            false,
            false,
            true,
            false,
        ),
    ];
    for (name, actions, hovered, focused, active, disabled) in cases {
        let mut state = InfieldButtonState::clear();
        run(&mut InfieldButton, &mut state, actions);
        assert_eq!(
            (state.hovered, state.focused, state.active, state.disabled),
            (hovered, focused, active, disabled),
            "{name}"
        );
    }
}

#[test]
fn infield_button_kinds_dimensions_and_view() {
    assert_eq!(InfieldButtonState::clear().icon(), IconName::Close);
    assert_eq!(InfieldButtonState::picker().icon(), IconName::ChevronDown);
    assert_eq!(
        InfieldButtonState::new(InfieldButtonKind::Icon(IconName::Add)).icon(),
        IconName::Add
    );
    let medium = InfieldButtonState::clear();
    assert!((medium.side(Scale::Desktop) - 32.0).abs() < 1e-6);
    assert!((medium.side(Scale::Mobile) - 40.0).abs() < 1e-6);
    assert!((medium.inset(Scale::Desktop) - 6.0).abs() < 1e-6);
    for size in [Size::S, Size::M, Size::L, Size::XL] {
        let mut state = InfieldButtonState::picker();
        state.size = size;
        for scale in SCALES {
            assert_eq!(
                state.view(Theme::Light, scale).node_count(),
                2,
                "{size:?}/{scale:?}"
            );
            assert!(
                state.icon_size(scale) < state.side(scale),
                "{size:?}/{scale:?}: icon fits"
            );
        }
    }
    assert_eq!(medium.role(), Role::Button);
}

#[test]
fn infield_button_field_view_and_host_widgets() {
    assert_eq!(InfieldButtonState::step_up().icon(), IconName::ChevronUp);
    assert_eq!(
        InfieldButtonState::step_down().icon(),
        IconName::ChevronDown
    );
    let fill = InfieldButtonState::clear().fill_side(Scale::Desktop);
    assert!((fill - 20.0).abs() < 1e-6, "32 - 2 * 6");
    for size in [Size::S, Size::M, Size::L, Size::XL] {
        for scale in SCALES {
            let button = InfieldButtonState::picker().with_size(size);
            assert_eq!(button.field_view(Theme::Light, scale).node_count(), 2);
            assert!(
                button.fill_side(scale) < button.side(scale),
                "{size:?}/{scale:?}"
            );
        }
    }
    assert!(InfieldButtonState::picker().with_disabled(true).disabled);

    for scale in SCALES {
        let count = |view: View| view.node_count();
        assert_eq!(
            count(NumberFieldState::new(Some(12.0)).view(Theme::Light, scale)),
            9
        );
        assert_eq!(count(PickerState::new().view(Theme::Light, scale)), 4);
        assert_eq!(
            count(ComboboxState::with_value("a").view(Theme::Light, scale)),
            6
        );
        let mut search = SearchState::new("");
        assert_eq!(count(search.view(Theme::Light, scale)), 5);
        search = SearchState::new("q");
        assert_eq!(count(search.view(Theme::Light, scale)), 7);
        search.options.is_disabled = true;
        assert_eq!(count(search.view(Theme::Light, scale)), 5);
    }
}

#[test]
fn asset_reducer_and_view_table() {
    let mut state = AssetState::new("clip.mp4", AssetKind::File);
    assert!(!state.is_selected());
    assert_eq!(state.role(), Role::Group);
    run(
        &mut Asset,
        &mut state,
        [AssetAction::SetSelected(true), AssetAction::Toggle],
    );
    assert!(!state.is_selected());
    run(&mut Asset, &mut state, [AssetAction::Toggle]);
    assert!(state.is_selected());
    let folder = AssetState::new("Folder", AssetKind::Folder).with_selected(true);
    for scale in SCALES {
        assert_eq!(state.view(Theme::Light, scale).node_count(), 3);
        assert_eq!(folder.view(Theme::Dark, scale).node_count(), 3);
    }
}

#[test]
fn disclosure_reducer_and_view_table() {
    use DisclosureAction::{Close, Open, SetDisabled, Toggle};
    let mut state = DisclosureState::new("Details", "Body");
    assert!(!state.is_open());
    assert!(!state.is_disabled());
    assert_eq!(state.role(), Role::DisclosureTriangle);

    run(&mut Disclosure, &mut state, [Toggle]);
    assert!(state.is_open());
    run(&mut Disclosure, &mut state, [SetDisabled(true), Toggle]);
    assert!(state.is_open());
    run(&mut Disclosure, &mut state, [Close, Open]);
    assert!(!state.is_open());
    run(&mut Disclosure, &mut state, [SetDisabled(false), Open]);
    assert!(state.is_open());

    let closed = DisclosureState::new("Details", "Body").with_size(Size::S);
    let open = closed.clone().with_open(true);
    for scale in SCALES {
        assert_eq!(closed.view(Theme::Light, scale).node_count(), 4);
        assert_eq!(open.view(Theme::Dark, scale).node_count(), 5);
    }
}

#[test]
fn notification_badge_reducer_and_view_table() {
    use NotificationBadgeAction::{Increment, SetMax, SetValue};
    let mut state = NotificationBadgeState::new(None);
    assert_eq!(state.text(), None);
    assert_eq!(state.role(), Role::Status);
    run(&mut NotificationBadge, &mut state, [Increment]);
    assert_eq!(state.text().as_deref(), Some("1"));
    run(
        &mut NotificationBadge,
        &mut state,
        [SetMax(9), SetValue(Some(10))],
    );
    assert_eq!(state.text().as_deref(), Some("9+"));
    run(
        &mut NotificationBadge,
        &mut state,
        [SetValue(Some(u32::MAX)), Increment],
    );
    assert_eq!(state.value, Some(u32::MAX));

    for variant in [
        NotificationBadgeVariant::Accent,
        NotificationBadgeVariant::Informative,
        NotificationBadgeVariant::Neutral,
        NotificationBadgeVariant::Negative,
    ] {
        for scale in SCALES {
            let dot = NotificationBadgeState::new(None).with_variant(variant);
            let badge = NotificationBadgeState::new(Some(3)).with_variant(variant);
            assert_eq!(dot.view(Theme::Light, scale).node_count(), 2);
            assert_eq!(badge.view(Theme::Dark, scale).node_count(), 2);
        }
    }
}

#[test]
fn select_box_group_reducer_and_view_table() {
    use SelectBoxGroupAction::{Clear, SetDisabled, SetMode, Toggle};
    let mut state = SelectBoxGroupState::new(SelectBoxMode::Single)
        .with_item(SelectBoxItem::new("A").with_description("Desc A"))
        .with_item(SelectBoxItem::new("B").with_disabled(true))
        .with_item(SelectBoxItem::new("C"));
    assert_eq!(state.role(), Role::Group);
    assert!(state.selected().is_empty());

    run(&mut SelectBoxGroup, &mut state, [Toggle(0), Toggle(2)]);
    assert_eq!(
        state.selected().iter().copied().collect::<Vec<_>>(),
        vec![2]
    );

    run(&mut SelectBoxGroup, &mut state, [Toggle(1), Toggle(99)]);
    assert_eq!(
        state.selected().iter().copied().collect::<Vec<_>>(),
        vec![2]
    );

    run(
        &mut SelectBoxGroup,
        &mut state,
        [SetMode(SelectBoxMode::Multiple), Toggle(0)],
    );
    assert_eq!(
        state.selected().iter().copied().collect::<Vec<_>>(),
        vec![0, 2]
    );

    run(
        &mut SelectBoxGroup,
        &mut state,
        [SetMode(SelectBoxMode::Single)],
    );
    assert_eq!(
        state.selected().iter().copied().collect::<Vec<_>>(),
        vec![0]
    );

    run(
        &mut SelectBoxGroup,
        &mut state,
        [SetDisabled(true), Toggle(2)],
    );
    assert!(state.is_disabled());
    assert_eq!(
        state.selected().iter().copied().collect::<Vec<_>>(),
        vec![0]
    );

    run(&mut SelectBoxGroup, &mut state, [Clear]);
    assert!(state.selected().is_empty());

    let unselected = SelectBoxGroupState::new(SelectBoxMode::Single)
        .with_item(SelectBoxItem::new("A").with_description("Desc"))
        .with_item(SelectBoxItem::new("B"));
    let mut selected = unselected.clone();
    run(&mut SelectBoxGroup, &mut selected, [Toggle(0)]);
    for scale in SCALES {
        assert_eq!(unselected.view(Theme::Light, scale).node_count(), 8);
        assert_eq!(selected.view(Theme::Dark, scale).node_count(), 9);
    }
}
