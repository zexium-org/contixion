use std::collections::BTreeSet;

use accesskit::{Node, Role};
use contixion_core::Reducer;
use contixion_input::Modifiers;

use crate::selection::SelectionMode;
use crate::virtual_list::FocusMove;

use super::{TreeRowMeta, TreeView, TreeViewAction, TreeViewState};

const TREE: [(u64, u64, bool); 5] = [
    (1, 0, true),
    (2, 1, true),
    (4, 2, false),
    (5, 2, false),
    (3, 1, false),
];

fn flatten(expanded: &BTreeSet<u64>) -> Vec<TreeRowMeta> {
    fn walk(parent: u64, depth: usize, expanded: &BTreeSet<u64>, out: &mut Vec<TreeRowMeta>) {
        for &(id, _, expandable) in TREE.iter().filter(|&&(_, owner, _)| owner == parent) {
            out.push(TreeRowMeta {
                id,
                depth,
                expandable,
            });
            if expanded.contains(&id) {
                walk(id, depth + 1, expanded, out);
            }
        }
    }
    let mut rows = Vec::new();
    walk(0, 0, expanded, &mut rows);
    rows
}

fn run(actions: &[TreeViewAction]) -> TreeViewState {
    let mut state = TreeViewState::new(SelectionMode::Multiple);
    let rows = flatten(&state.expanded);
    let _ = TreeView.reduce(&mut state, TreeViewAction::SetRows(rows));
    for action in actions {
        let _ = TreeView.reduce(&mut state, action.clone());
        let rows = flatten(&state.expanded);
        let _ = TreeView.reduce(&mut state, TreeViewAction::SetRows(rows));
    }
    state
}

fn ids(state: &TreeViewState) -> Vec<u64> {
    state.rows.iter().map(|row| row.id).collect()
}

fn click(id: u64) -> TreeViewAction {
    TreeViewAction::Click {
        id,
        modifiers: Modifiers::default(),
    }
}

use FocusMove::{Down, End, Home, Up};
use TreeViewAction::{Collapse, Expand, Focus, Left, Right, Toggle};

type Case = (&'static str, Vec<TreeViewAction>, Vec<u64>, Option<u64>);

#[test]
fn key_table() {
    let cases: [Case; 14] = [
        ("initially only root children", vec![], vec![1], None),
        (
            "Expand reveals children",
            vec![Expand(1)],
            vec![1, 2, 3],
            None,
        ),
        ("leaves do not expand", vec![Expand(3)], vec![1], None),
        ("Toggle flips", vec![Toggle(1), Toggle(1)], vec![1], None),
        (
            "Right expands a collapsed row",
            vec![Focus(Down), Right],
            vec![1, 2, 3],
            Some(1),
        ),
        (
            "Right on an expanded row goes to its first child",
            vec![Focus(Down), Right, Right],
            vec![1, 2, 3],
            Some(2),
        ),
        (
            "Left collapses an expanded row",
            vec![Focus(Down), Right, Left],
            vec![1],
            Some(1),
        ),
        (
            "Left goes to the parent if not collapsible",
            vec![Expand(1), Focus(Down), Focus(Down), Left],
            vec![1, 2, 3],
            Some(1),
        ),
        (
            "Left at root does not move",
            vec![Focus(Down), Left],
            vec![1],
            Some(1),
        ),
        (
            "Right on a leaf does not move",
            vec![Expand(1), Focus(End), Right],
            vec![1, 2, 3],
            Some(3),
        ),
        (
            "collapsing a row moves focus from a descendant to it",
            vec![Expand(1), Expand(2), click(4), Collapse(1)],
            vec![1],
            Some(1),
        ),
        (
            "arrows stop at the ends",
            vec![
                Expand(1),
                Focus(Down),
                Focus(Up),
                Focus(Up),
                Focus(End),
                Focus(Down),
            ],
            vec![1, 2, 3],
            Some(3),
        ),
        (
            "Home goes to the first row",
            vec![Expand(1), Focus(End), Focus(Home)],
            vec![1, 2, 3],
            Some(1),
        ),
        (
            "expansion is kept while hidden",
            vec![Expand(1), Expand(2), Collapse(1), Expand(1)],
            vec![1, 2, 4, 5, 3],
            None,
        ),
    ];
    for (name, actions, rows, focused) in cases {
        let state = run(&actions);
        assert_eq!(ids(&state), rows, "{name}");
        assert_eq!(state.focused, focused, "{name}");
    }
}

#[test]
fn selection_survives_collapse_and_ranges_over_visible_rows() {
    let state = run(&[
        TreeViewAction::Expand(1),
        click(2),
        TreeViewAction::Click {
            id: 3,
            modifiers: Modifiers {
                shift: true,
                ..Modifiers::default()
            },
        },
    ]);
    let selected: Vec<u64> = state.selection.selected().iter().copied().collect();
    assert_eq!(selected, [2, 3]);
    let state = run(&[Expand(1), click(2), Collapse(1)]);
    assert!(state.selection.contains(&2));
}

#[test]
fn set_rows_drops_a_missing_focus() {
    let mut state = run(&[Expand(1), click(2)]);
    let _ = TreeView.reduce(&mut state, TreeViewAction::SetRows(Vec::new()));
    assert_eq!(state.focused, None);
}

#[test]
fn accessibility_reports_level_expansion_and_position() {
    let state = run(&[Expand(1), Expand(2), click(4)]);
    let node = |index| state.item_node(index);
    let root = node(0);
    assert_eq!(root.as_ref().map(Node::role), Some(Role::TreeItem));
    assert_eq!(root.as_ref().and_then(Node::is_expanded), Some(true));
    let leaf = node(2);
    assert_eq!(leaf.as_ref().and_then(Node::level), Some(2));
    assert_eq!(leaf.as_ref().and_then(Node::position_in_set), Some(2));
    assert_eq!(leaf.as_ref().and_then(Node::size_of_set), Some(5));
    assert_eq!(leaf.as_ref().and_then(Node::is_expanded), None);
    assert_eq!(leaf.as_ref().and_then(Node::is_selected), Some(true));
    assert!(node(5).is_none());
    assert_eq!(state.accesskit_node().size_of_set(), Some(5));
}
