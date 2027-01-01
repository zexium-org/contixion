use super::helpers::*;
use crate::schema::{BehaviorFailure, BehaviorTest};
use contixion_core::Reducer;
use contixion_widgets::{
    ColorArea, ColorAreaAction, ColorAreaState, ColorSlider, ColorSliderAction, ColorSliderState,
    ColorWheel, ColorWheelAction, ColorWheelState, ListView, ListViewAction, ListViewState,
    SelectionMode, Swatch, SwatchAction, SwatchGroup, SwatchGroupAction, SwatchGroupState,
    SwatchState, Tabs, TabsAction, TabsState, TreeRowMeta, TreeView, TreeViewAction, TreeViewState,
};
use contixion_widgets_extras::{
    ColorField, ColorFieldAction, ColorFieldState, TopNav, TopNavAction, TopNavState,
};
use std::collections::BTreeSet;

fn list_view_action(text: &str) -> Option<ListViewAction> {
    let (name, args) = call(text)?;
    if let Some(modifiers) = click_modifiers(name) {
        return Some(ListViewAction::Click {
            index: args.trim().parse().ok()?,
            modifiers,
        });
    }
    match name {
        "Focus" => focus_move(args).map(ListViewAction::Focus),
        "Activate" => Some(ListViewAction::Activate),
        "SelectAll" => Some(ListViewAction::SelectAll),
        "Clear" => Some(ListViewAction::Clear),
        "SetRowCount" => args.trim().parse().ok().map(ListViewAction::SetRowCount),
        _ => None,
    }
}

/// Init: `selects` (`single`/`multiple`/`none`), `rows` (default 5).
/// Ops: `Click(i)`, `ShiftClick(i)`, `CtrlClick(i)`, `Focus(Up|Down|Home|End)`, `Activate`,
/// `SelectAll`, `Clear`, `SetRowCount(n)`.
/// Expect: `selected=i,j`, `focused=i`, `rows=n`.
pub(super) fn behavior_list_view(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut fail = |message: String| {
        failures.push(BehaviorFailure {
            name: b.name.clone(),
            message,
        });
    };
    let rows = b
        .initial
        .get("rows")
        .and_then(|value| value.parse().ok())
        .unwrap_or(5);
    let mut state = ListViewState::new(rows, selection_mode(b));
    for text in &b.sequence {
        match list_view_action(text) {
            Some(action) => {
                let _ = ListView.reduce(&mut state, action);
            }
            None => fail(format!("unrecognized operation: {text}")),
        }
    }
    let selected = joined(state.selection.selected().iter());
    let focused = index_text(state.focused);
    let row_count = state.row_count.to_string();
    for exp in &b.expected {
        let ok = match exp.split_once('=') {
            Some(("selected", value)) => value == selected,
            Some(("focused", value)) => value == focused,
            Some(("rows", value)) => value == row_count,
            _ => false,
        };
        if !ok {
            fail(format!(
                "expected: {exp}, actual: selected={selected} focused={focused} rows={row_count}"
            ));
        }
    }
}

fn selection_mode(b: &BehaviorTest) -> SelectionMode {
    match b.initial.get("selects").map(String::as_str) {
        Some("multiple") => SelectionMode::Multiple,
        Some("none") => SelectionMode::None,
        _ => SelectionMode::Single,
    }
}

/// Tree 1(2(4, 5), 3) as (id, parent (0 = root), has children).
const TREE: [(u64, u64, bool); 5] = [
    (1, 0, true),
    (2, 1, true),
    (4, 2, false),
    (5, 2, false),
    (3, 1, false),
];

fn flatten_tree(parent: u64, depth: usize, expanded: &BTreeSet<u64>) -> Vec<TreeRowMeta> {
    TREE.iter()
        .filter(|&&(_, owner, _)| owner == parent)
        .flat_map(|&(id, _, expandable)| {
            let row = TreeRowMeta {
                id,
                depth,
                expandable,
            };
            let children = if expanded.contains(&id) {
                flatten_tree(id, depth + 1, expanded)
            } else {
                Vec::new()
            };
            std::iter::once(row).chain(children)
        })
        .collect()
}

fn tree_view_action(text: &str) -> Option<TreeViewAction> {
    let (name, args) = call(text)?;
    let id = || args.trim().parse::<u64>().ok();
    if let Some(modifiers) = click_modifiers(name) {
        return Some(TreeViewAction::Click {
            id: id()?,
            modifiers,
        });
    }
    match name {
        "Toggle" => id().map(TreeViewAction::Toggle),
        "Expand" => id().map(TreeViewAction::Expand),
        "Collapse" => id().map(TreeViewAction::Collapse),
        "Focus" => focus_move(args).map(TreeViewAction::Focus),
        "Left" => Some(TreeViewAction::Left),
        "Right" => Some(TreeViewAction::Right),
        "Activate" => Some(TreeViewAction::Activate),
        _ => None,
    }
}

/// Ops: `Toggle(id)`, `Expand(id)`, `Collapse(id)`, `Click(id)`, `Focus(..)`, `Left`, `Right`,
/// `Activate`.
/// Expect: `rows=`, `focused=`, `expanded=`, `selected=`.
pub(super) fn behavior_tree_view(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut fail = |message: String| {
        failures.push(BehaviorFailure {
            name: b.name.clone(),
            message,
        });
    };
    let mut state = TreeViewState::new(selection_mode(b));
    let reflow = |state: &mut TreeViewState| {
        let rows = flatten_tree(0, 0, &state.expanded);
        let _ = TreeView.reduce(state, TreeViewAction::SetRows(rows));
    };
    reflow(&mut state);
    for text in &b.sequence {
        match tree_view_action(text) {
            Some(action) => {
                let _ = TreeView.reduce(&mut state, action);
                reflow(&mut state);
            }
            None => fail(format!("unrecognized operation: {text}")),
        }
    }
    let rows = joined(state.rows.iter().map(|row| row.id));
    let focused = state.focused.map_or_else(String::new, |id| id.to_string());
    let expanded = joined(state.expanded.iter());
    let selected = joined(state.selection.selected().iter());
    for exp in &b.expected {
        let ok = match exp.split_once('=') {
            Some(("rows", value)) => value == rows,
            Some(("focused", value)) => value == focused,
            Some(("expanded", value)) => value == expanded,
            Some(("selected", value)) => value == selected,
            _ => false,
        };
        if !ok {
            fail(format!(
                "expected: {exp}, actual: rows={rows} focused={focused} expanded={expanded} selected={selected}"
            ));
        }
    }
}

pub(super) fn behavior_tabs(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut tabs = Tabs;
    let mut state = TabsState::new();
    for action_str in &b.sequence {
        if action_str == "SelectTab(1)" {
            tabs.reduce(&mut state, TabsAction::SelectTab(1));
        }
    }
    for exp in &b.expected {
        if exp == "selected_index=1" && state.selected_index != 1 {
            failures.push(BehaviorFailure {
                name: b.name.clone(),
                message: format!(
                    "expected: selected_index=1, actual: {}",
                    state.selected_index
                ),
            });
        }
    }
}

pub(super) fn behavior_top_nav(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut tn = TopNav;
    let mut state = TopNavState::new();
    for action_str in &b.sequence {
        if action_str == "Select(1)" {
            tn.reduce(&mut state, TopNavAction::Select(1));
        }
    }
    for exp in &b.expected {
        if exp == "selected_index=1" && state.selected_index != Some(1) {
            failures.push(BehaviorFailure {
                name: b.name.clone(),
                message: format!(
                    "expected: selected_index=1, actual: {:?}",
                    state.selected_index
                ),
            });
        }
    }
}

pub(super) fn behavior_color_area(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut area = ColorArea;
    let mut state = ColorAreaState::new();
    for action_str in &b.sequence {
        if action_str == "SetCoordinates(0.5, 0.5)" {
            area.reduce(&mut state, ColorAreaAction::SetCoordinates(0.5, 0.5));
        }
    }
    for exp in &b.expected {
        if exp == "x=0.5" && (state.x() - 0.5).abs() > 0.001 {
            failures.push(BehaviorFailure {
                name: b.name.clone(),
                message: format!("expected: x=0.5, actual: {}", state.x()),
            });
        }
        if exp == "y=0.5" && (state.y() - 0.5).abs() > 0.001 {
            failures.push(BehaviorFailure {
                name: b.name.clone(),
                message: format!("expected: y=0.5, actual: {}", state.y()),
            });
        }
    }
}

pub(super) fn behavior_color_slider(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut slider = ColorSlider;
    let mut state = ColorSliderState::new();
    for action_str in &b.sequence {
        if action_str == "SetValue(0.75)" {
            slider.reduce(&mut state, ColorSliderAction::SetValue(0.75));
        }
    }
    for exp in &b.expected {
        if exp == "value=0.75" && (state.value() - 0.75).abs() > 0.001 {
            failures.push(BehaviorFailure {
                name: b.name.clone(),
                message: format!("expected: value=0.75, actual: {}", state.value()),
            });
        }
    }
}

pub(super) fn behavior_color_wheel(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut wheel = ColorWheel;
    let mut state = ColorWheelState::new();
    for action_str in &b.sequence {
        if action_str == "SetHue(180.0)" {
            wheel.reduce(&mut state, ColorWheelAction::SetHue(180.0));
        }
    }
    for exp in &b.expected {
        if exp == "hue=180.0" && (state.hue() - 180.0).abs() > 0.001 {
            failures.push(BehaviorFailure {
                name: b.name.clone(),
                message: format!("expected: hue=180.0, actual: {}", state.hue()),
            });
        }
    }
}

pub(super) fn behavior_color_field(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut field = ColorField;
    let mut state = ColorFieldState::new();
    for action_str in &b.sequence {
        if action_str == "SetColor(#ff0000)" {
            field.reduce(
                &mut state,
                ColorFieldAction::SetColor("#ff0000".to_string()),
            );
        }
    }
    for exp in &b.expected {
        if exp == "value=#ff0000" && state.value() != "#ff0000" {
            failures.push(BehaviorFailure {
                name: b.name.clone(),
                message: format!("expected: value=#ff0000, actual: {}", state.value()),
            });
        }
    }
}

pub(super) fn behavior_swatch(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut swatch = Swatch;
    let mut state = SwatchState::new([1.0, 0.0, 0.0, 1.0]);
    for action_str in &b.sequence {
        if action_str == "ToggleSelected" {
            swatch.reduce(&mut state, SwatchAction::ToggleSelected);
        }
    }
    for exp in &b.expected {
        if exp == "selected=true" && !state.is_selected {
            failures.push(BehaviorFailure {
                name: b.name.clone(),
                message: "expected: selected=true, actual: false".to_string(),
            });
        }
    }
}

pub(super) fn behavior_swatch_group(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut group = SwatchGroup;
    let mut state = SwatchGroupState::new();
    for action_str in &b.sequence {
        if action_str == "Select(#00ff00)" {
            group.reduce(&mut state, SwatchGroupAction::Select("#00ff00".to_string()));
        }
    }
    for exp in &b.expected {
        if exp == "selected=#00ff00" && state.selected.as_deref() != Some("#00ff00") {
            failures.push(BehaviorFailure {
                name: b.name.clone(),
                message: format!("expected: selected=#00ff00, actual: {:?}", state.selected),
            });
        }
    }
}
