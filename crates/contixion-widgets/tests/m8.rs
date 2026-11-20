//! M8: `Dropzone` の受理・状態・描画の節点数。内部ドラッグの部品は `host.rs` の単体テストが検証する。

use contixion_core::Reducer;
use contixion_tokens::{Scale, Theme};
use contixion_widgets::{Dropzone, DropzoneAction, DropzoneState, FILES};

/// ホストが決める内部ドラッグの種類。
const ROW: u32 = 1;

fn run(mut state: DropzoneState, actions: Vec<DropzoneAction>) -> DropzoneState {
    for action in actions {
        Dropzone.reduce(&mut state, action);
    }
    state
}

#[test]
fn dropzone_reducer_table() {
    use DropzoneAction::{DragEnter, DragLeave, SetDisabled, SetFocused};
    /// (名前, 操作列, `drag_over`, `focused`, `disabled`)
    type Case = (&'static str, Vec<DropzoneAction>, bool, bool, bool);
    let cases: [Case; 11] = [
        ("initial", vec![], false, false, false),
        ("enter accepted", vec![DragEnter(FILES)], true, false, false),
        ("enter rejected", vec![DragEnter(ROW)], false, false, false),
        (
            "enter then leave",
            vec![DragEnter(FILES), DragLeave],
            false,
            false,
            false,
        ),
        (
            "enter then drop",
            vec![DragEnter(FILES), DropzoneAction::Drop(FILES)],
            false,
            false,
            false,
        ),
        (
            "kind switches to rejected",
            vec![DragEnter(FILES), DragEnter(ROW)],
            false,
            false,
            false,
        ),
        (
            "disabled rejects",
            vec![SetDisabled(true), DragEnter(FILES)],
            false,
            false,
            true,
        ),
        (
            "disabling clears drag",
            vec![DragEnter(FILES), SetDisabled(true)],
            false,
            false,
            true,
        ),
        ("focus", vec![SetFocused(true)], false, true, false),
        (
            "disabling clears focus",
            vec![SetFocused(true), SetDisabled(true)],
            false,
            false,
            true,
        ),
        (
            "disabled ignores focus",
            vec![SetDisabled(true), SetFocused(true)],
            false,
            false,
            true,
        ),
    ];
    for (name, actions, drag_over, focused, disabled) in cases {
        let state = run(DropzoneState::new("Drop"), actions);
        assert_eq!(state.drag_over(), drag_over, "{name}: drag_over");
        assert_eq!(state.focused, focused, "{name}: focused");
        assert_eq!(state.is_disabled(), disabled, "{name}: disabled");
    }
}

#[test]
fn dropzone_accepts_only_listed_kinds_while_enabled() {
    let files_only = DropzoneState::new("Drop");
    assert!(files_only.can_accept(FILES));
    assert!(!files_only.can_accept(ROW));

    let both = DropzoneState::new("Drop").with_accepts([FILES, ROW]);
    assert!(both.can_accept(FILES) && both.can_accept(ROW));
    assert!(!both.can_accept(9));

    assert!(
        !DropzoneState::new("Drop")
            .with_accepts([])
            .can_accept(FILES)
    );
    assert!(!both.with_disabled(true).can_accept(FILES));
}

#[test]
fn dropzone_view_node_counts() {
    let plain = DropzoneState::new("Drop");
    let with_body = DropzoneState::new("Drop").with_body("here");
    let dragged = run(with_body.clone(), vec![DropzoneAction::DragEnter(FILES)]);
    let focused = run(with_body.clone(), vec![DropzoneAction::SetFocused(true)]);
    for scale in [Scale::Desktop, Scale::Mobile] {
        let count = |state: &DropzoneState| state.view(Theme::Light, scale).node_count();
        // 根、内容の列、タイトル、本文 + 破線 (上下 31 本ずつ、左右 12 本ずつ)。
        assert_eq!(count(&plain), 2 + 1 + 86, "{scale:?}: plain");
        assert_eq!(count(&with_body), 2 + 2 + 86, "{scale:?}: body");
        assert_eq!(count(&dragged), count(&with_body), "{scale:?}: drag over");
        assert_eq!(count(&focused), count(&with_body), "{scale:?}: focused");
        assert_eq!(
            count(&with_body.clone().with_disabled(true)),
            count(&with_body),
            "{scale:?}: disabled"
        );
    }
}

#[test]
fn dropzone_node_exposes_label_and_disabled() {
    let node = DropzoneState::new("Drop").node();
    assert_eq!(node.role(), accesskit::Role::Group);
    assert_eq!(node.label(), Some("Drop"));
    assert!(!node.is_disabled());
    assert!(
        DropzoneState::new("Drop")
            .with_disabled(true)
            .node()
            .is_disabled()
    );
    assert_eq!(DropzoneState::new("Drop").role(), accesskit::Role::Group);
}
