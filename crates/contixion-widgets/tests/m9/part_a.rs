use accesskit::Role;
use contixion_core::Reducer;
use contixion_widgets::tokens::{Scale, Theme};
use contixion_widgets::{
    AlertBanner, AlertBannerAction, AlertBannerState, AlertBannerVariant, AlertDialog,
    AlertDialogAction, AlertDialogState, ContextualHelp, ContextualHelpAction, ContextualHelpState,
    Tags, TagsAction, TagsState, View,
};
use contixion_widgets_extras::{
    FieldGroupLayout, FieldGroupState, Modal, ModalAction, ModalKind, ModalState, Underlay,
    UnderlayAction, UnderlayState,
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
