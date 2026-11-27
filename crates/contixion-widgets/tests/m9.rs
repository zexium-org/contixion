//! M9: `AlertBanner`, `AlertDialog`, `Underlay`, `Modal`, `ContextualHelp`, `FieldGroup`, `Tags`,
//! `InfieldButton` の Reducer 表、配置の純関数、描画の節点数。

use accesskit::Role;
use contixion_core::Reducer;
use contixion_widgets::tokens::{Scale, Theme};
use contixion_widgets::{
    AlertBanner, AlertBannerAction, AlertBannerState, AlertBannerVariant, AlertDialog,
    AlertDialogAction, AlertDialogState, ComboboxState, ContextualHelp, ContextualHelpAction,
    ContextualHelpState, IconName, InfieldButton, InfieldButtonAction, InfieldButtonKind,
    InfieldButtonState, NumberFieldState, PickerState, SearchState, SelectBoxGroup,
    SelectBoxGroupAction, SelectBoxGroupState, SelectBoxItem, SelectBoxMode, Size, Tags,
    TagsAction, TagsState, View,
};
use contixion_widgets_extras::{
    Asset, AssetAction, AssetKind, AssetState, Disclosure, DisclosureAction, DisclosureState,
    FieldGroupLayout, FieldGroupState, Modal, ModalAction, ModalKind, ModalState,
    NotificationBadge, NotificationBadgeAction, NotificationBadgeState, NotificationBadgeVariant,
    Underlay, UnderlayAction, UnderlayState,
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

#[test]
fn alert_banner_reducer_and_view_table() {
    let mut state = AlertBannerState::new("Text");
    assert!(!state.is_open());
    run(&mut AlertBanner, &mut state, [AlertBannerAction::Open]);
    assert!(state.is_open());
    run(&mut AlertBanner, &mut state, [AlertBannerAction::Close]);
    assert!(!state.is_open());

    let open = |variant, dismissible| {
        AlertBannerState::new("Text")
            .with_variant(variant)
            .with_dismissible(dismissible)
            .with_open(true)
    };
    for scale in SCALES {
        let count = |state: &AlertBannerState| state.view(Theme::Light, scale).node_count();
        assert_eq!(count(&state), 1, "{scale:?}: closed");
        assert_eq!(count(&open(AlertBannerVariant::Neutral, false)), 2);
        assert_eq!(count(&open(AlertBannerVariant::Informative, false)), 3);
        assert_eq!(count(&open(AlertBannerVariant::Negative, false)), 3);
        assert_eq!(count(&open(AlertBannerVariant::Negative, true)), 4);
    }
    assert_eq!(state.role(), Role::Alert);
}

#[test]
fn alert_dialog_reducer_table() {
    use AlertDialogAction::{Cancel, Confirm, Open, Secondary};
    /// (名前, 初期状態, 操作列, 最後の `open`)
    type Case = (
        &'static str,
        fn() -> AlertDialogState,
        Vec<AlertDialogAction>,
        bool,
    );
    let plain = || AlertDialogState::new("T", "D");
    let full = || {
        AlertDialogState::new("T", "D")
            .with_secondary("S")
            .with_cancel("C")
    };
    let cases: [Case; 8] = [
        ("initial", plain, vec![], true),
        ("confirm", plain, vec![Confirm], false),
        ("reopen", plain, vec![Confirm, Open], true),
        ("secondary without label", plain, vec![Secondary], true),
        ("cancel without label", plain, vec![Cancel], true),
        ("secondary with label", full, vec![Secondary], false),
        ("cancel with label", full, vec![Cancel], false),
        ("confirm with labels", full, vec![Confirm], false),
    ];
    for (name, make, actions, open) in cases {
        let mut state = make();
        run(&mut AlertDialog, &mut state, actions);
        assert_eq!(state.is_open(), open, "{name}");
    }
    assert_eq!(plain().role(), Role::AlertDialog);
}

#[test]
fn alert_dialog_view_grows_with_buttons() {
    let base = AlertDialogState::new("T", "D");
    let with_cancel = base.clone().with_cancel("C");
    let with_both = with_cancel.clone().with_secondary("S");
    for scale in SCALES {
        let count = |state: &AlertDialogState| state.view(Theme::Light, scale).node_count();
        assert!(count(&with_cancel) > count(&base), "{scale:?}: cancel");
        assert!(
            count(&with_both) > count(&with_cancel),
            "{scale:?}: secondary"
        );
        let mut closed = base.clone();
        run(&mut AlertDialog, &mut closed, [AlertDialogAction::Confirm]);
        assert_eq!(count(&closed), 1, "{scale:?}: closed");
    }
}

#[test]
fn underlay_color_and_reducer() {
    let mut state = UnderlayState::new();
    assert!(!state.is_open());
    run(&mut Underlay, &mut state, [UnderlayAction::Open]);
    assert!(state.is_open());
    run(&mut Underlay, &mut state, [UnderlayAction::Close]);
    assert!(!state.is_open());
    for scale in SCALES {
        for (theme, expected) in [(Theme::Light, 0.4), (Theme::Dark, 0.6)] {
            let color = state.color(theme, scale);
            assert!(
                (color[3] - expected).abs() < 1e-6,
                "{theme:?}/{scale:?}: opacity"
            );
        }
    }
    assert_eq!(
        state
            .with_open(true)
            .view(Theme::Light, Scale::Desktop, [10.0, 10.0])
            .node_count(),
        1
    );
    assert_eq!(state.role(), Role::GenericContainer);
}

#[test]
fn modal_content_rect_table() {
    let viewport = [800.0, 600.0];
    let content = [400.0, 200.0];
    let cases: [(&str, ModalKind, [f32; 4]); 3] = [
        ("default", ModalKind::Default, [200.0, 200.0, 400.0, 200.0]),
        (
            "fullscreen",
            ModalKind::Fullscreen,
            [20.0, 20.0, 760.0, 560.0],
        ),
        (
            "takeover",
            ModalKind::FullscreenTakeover,
            [0.0, 0.0, 800.0, 600.0],
        ),
    ];
    for (name, kind, expected) in cases {
        assert_eq!(
            ModalState::new(kind).content_rect(viewport, content),
            expected,
            "{name}"
        );
    }
    assert_eq!(
        ModalState::new(ModalKind::Default).content_rect([100.0, 100.0], [300.0, 400.0]),
        [0.0, 0.0, 300.0, 400.0]
    );
}

#[test]
fn modal_reducer_and_view() {
    let mut state = ModalState::new(ModalKind::Default);
    assert!(!state.is_open());
    let closed = state.view_with(
        Theme::Light,
        Scale::Desktop,
        [480.0, 320.0],
        [100.0, 50.0],
        View::boxed(),
    );
    assert_eq!(closed.node_count(), 1);
    run(&mut Modal, &mut state, [ModalAction::Open]);
    assert!(state.is_open());
    for kind in [
        ModalKind::Default,
        ModalKind::Fullscreen,
        ModalKind::FullscreenTakeover,
    ] {
        let open = ModalState::new(kind).with_open(true);
        let view = open.view_with(
            Theme::Light,
            Scale::Desktop,
            [480.0, 320.0],
            [100.0, 50.0],
            View::boxed(),
        );
        assert_eq!(view.node_count(), 3, "{kind:?}");
    }
    run(&mut Modal, &mut state, [ModalAction::Close]);
    assert!(!state.is_open());
    assert_eq!(state.role(), Role::Dialog);
}

#[test]
fn contextual_help_reducer_table() {
    use ContextualHelpAction::{Close, Open, SetDisabled, Toggle};
    /// (名前, 操作列, `open`, `disabled`)
    type Case = (&'static str, Vec<ContextualHelpAction>, bool, bool);
    let cases: [Case; 8] = [
        ("initial", vec![], false, false),
        ("toggle", vec![Toggle], true, false),
        ("toggle twice", vec![Toggle, Toggle], false, false),
        ("open then close", vec![Open, Close], false, false),
        (
            "disabled rejects open",
            vec![SetDisabled(true), Open],
            false,
            true,
        ),
        (
            "disabled rejects toggle",
            vec![SetDisabled(true), Toggle],
            false,
            true,
        ),
        (
            "disabling closes",
            vec![Open, SetDisabled(true)],
            false,
            true,
        ),
        (
            "re-enabled opens",
            vec![SetDisabled(true), SetDisabled(false), Open],
            true,
            false,
        ),
    ];
    for (name, actions, open, disabled) in cases {
        let mut state = ContextualHelpState::new("T", "B");
        run(&mut ContextualHelp, &mut state, actions);
        assert_eq!(state.is_open(), open, "{name}: open");
        assert_eq!(state.is_disabled(), disabled, "{name}: disabled");
    }
}

#[test]
fn contextual_help_view_node_counts() {
    let closed = ContextualHelpState::new("T", "B");
    let open = closed.clone().with_open(true);
    let disabled_open = closed.clone().with_disabled(true).with_open(true);
    for scale in SCALES {
        let count = |state: &ContextualHelpState| state.view(Theme::Light, scale).node_count();
        assert_eq!(count(&closed), 3, "{scale:?}: closed");
        assert_eq!(count(&open), 6, "{scale:?}: open");
        assert_eq!(count(&disabled_open), 3, "{scale:?}: disabled never opens");
    }
    assert_eq!(closed.role(), Role::Button);
}

#[test]
fn field_group_layout_and_help_text() {
    let fields = || vec![View::boxed(), View::boxed()];
    let plain = FieldGroupState::new();
    let helped = FieldGroupState::new().with_help_text("Help");
    let horizontal = FieldGroupState::new().with_layout(FieldGroupLayout::Horizontal);
    for scale in SCALES {
        let count =
            |state: &FieldGroupState| state.view_with(Theme::Light, scale, fields()).node_count();
        assert_eq!(count(&plain), 4, "{scale:?}: plain");
        assert!(count(&helped) > count(&plain), "{scale:?}: help text");
        assert_eq!(count(&horizontal), count(&plain), "{scale:?}: horizontal");
    }
    assert_eq!(plain.layout, FieldGroupLayout::Vertical);
    assert_eq!(plain.role(), Role::Group);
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
fn tags_reducer_table() {
    use TagsAction::{
        Add, DeleteFocused, FocusNext, FocusPrevious, Remove, SetDisabled, SetFocused,
    };
    /// (名前, 固定する添字, 操作列, 項目, 焦点)
    type Case = (
        &'static str,
        Vec<usize>,
        Vec<TagsAction>,
        &'static str,
        Option<usize>,
    );
    let cases: [Case; 15] = [
        ("initial", vec![], vec![], "a,b,c", None),
        ("remove middle", vec![], vec![Remove(1)], "a,c", None),
        ("remove fixed", vec![1], vec![Remove(1)], "a,b,c", None),
        (
            "remove out of range",
            vec![],
            vec![Remove(9)],
            "a,b,c",
            None,
        ),
        ("add", vec![], vec![Add("d".into())], "a,b,c,d", None),
        ("next from none", vec![], vec![FocusNext], "a,b,c", Some(0)),
        (
            "next stops at end",
            vec![],
            vec![SetFocused(Some(2)), FocusNext],
            "a,b,c",
            Some(2),
        ),
        (
            "previous from none",
            vec![],
            vec![FocusPrevious],
            "a,b,c",
            Some(2),
        ),
        (
            "previous stops at start",
            vec![],
            vec![SetFocused(Some(0)), FocusPrevious],
            "a,b,c",
            Some(0),
        ),
        (
            "focus out of range",
            vec![],
            vec![SetFocused(Some(7))],
            "a,b,c",
            None,
        ),
        (
            "delete focused",
            vec![],
            vec![SetFocused(Some(1)), DeleteFocused],
            "a,c",
            Some(1),
        ),
        (
            "delete last focused",
            vec![],
            vec![SetFocused(Some(2)), DeleteFocused],
            "a,b",
            Some(1),
        ),
        (
            "remove before focus",
            vec![],
            vec![SetFocused(Some(2)), Remove(0)],
            "b,c",
            Some(1),
        ),
        (
            "disabled ignores",
            vec![],
            vec![SetDisabled(true), Remove(0)],
            "a,b,c",
            None,
        ),
        (
            "disabling clears focus",
            vec![],
            vec![SetFocused(Some(1)), SetDisabled(true)],
            "a,b,c",
            None,
        ),
    ];
    for (name, fixed, actions, expected, focused) in cases {
        let mut state = tags(&fixed);
        run(&mut Tags, &mut state, actions);
        assert_eq!(labels(&state), expected, "{name}: labels");
        assert_eq!(state.focused(), focused, "{name}: focused");
    }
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
