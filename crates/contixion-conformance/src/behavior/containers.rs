use super::helpers::*;
use crate::schema::{BehaviorFailure, BehaviorTest};
use contixion_core::Reducer;
use contixion_widgets::{
    Accordion, AccordionAction, AccordionState, Avatar, AvatarAction, AvatarState, Breadcrumbs,
    BreadcrumbsAction, BreadcrumbsState, Card, CardAction, CardState, Dialog, DialogAction,
    DialogState, Modifiers, Sidenav, SidenavAction, SidenavState, Table, TableAction, TableState,
    Toast, ToastAction, ToastState, Tray, TrayAction, TrayState,
};
use contixion_widgets_extras::{SplitView, SplitViewAction, SplitViewState};

pub(super) fn behavior_dialog(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut dialog = Dialog;
    let mut state = DialogState::new("Title");
    state.open = true;
    for action_str in &b.sequence {
        if action_str == "Dismiss" {
            dialog.reduce(&mut state, DialogAction::Dismiss);
        }
    }
    for exp in &b.expected {
        if exp == "open=false" && state.open {
            failures.push(BehaviorFailure {
                name: b.name.clone(),
                message: "expected: open=false, actual: true".to_string(),
            });
        }
    }
}

pub(super) fn behavior_toast(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut toast = Toast;
    let mut state = ToastState::new("Message");
    state.open = true;
    for action_str in &b.sequence {
        if action_str == "Close" {
            toast.reduce(&mut state, ToastAction::Close);
        }
    }
    for exp in &b.expected {
        if exp == "open=false" && state.open {
            failures.push(BehaviorFailure {
                name: b.name.clone(),
                message: "expected: open=false, actual: true".to_string(),
            });
        }
    }
}

pub(super) fn behavior_tray(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut tray = Tray;
    let mut state = TrayState::new();
    state.open = true;
    for action_str in &b.sequence {
        if action_str == "Close" {
            tray.reduce(&mut state, TrayAction::Close);
        }
    }
    for exp in &b.expected {
        if exp == "open=false" && state.open {
            failures.push(BehaviorFailure {
                name: b.name.clone(),
                message: "expected: open=false, actual: true".to_string(),
            });
        }
    }
}

pub(super) fn behavior_accordion(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut accordion = Accordion;
    let mut state = AccordionState::new();
    for action_str in &b.sequence {
        if action_str == "Toggle(0)" {
            accordion.reduce(&mut state, AccordionAction::Toggle(0));
        }
    }
    for exp in &b.expected {
        if exp == "open_index=0" && state.open_indexes != vec![0] {
            failures.push(BehaviorFailure {
                name: b.name.clone(),
                message: format!("expected: open_index=0, actual: {:?}", state.open_indexes),
            });
        }
    }
}

pub(super) fn behavior_avatar(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut avatar = Avatar;
    let mut state = AvatarState::new();
    for action_str in &b.sequence {
        if action_str == "SetDisabled(true)" {
            avatar.reduce(&mut state, AvatarAction::SetDisabled(true));
        }
    }
    for exp in &b.expected {
        if exp == "disabled=true" && !state.is_disabled {
            failures.push(BehaviorFailure {
                name: b.name.clone(),
                message: "expected: disabled=true, actual: false".to_string(),
            });
        }
    }
}

pub(super) fn behavior_breadcrumbs(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut bc = Breadcrumbs;
    let mut state = BreadcrumbsState::new();
    for action_str in &b.sequence {
        if action_str == "Select(1)" {
            bc.reduce(&mut state, BreadcrumbsAction::Select(1));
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

pub(super) fn behavior_card(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut card = Card;
    let mut state = CardState::new("Test");
    for action_str in &b.sequence {
        if action_str == "ToggleSelected" {
            card.reduce(&mut state, CardAction::ToggleSelected);
        }
    }
    for exp in &b.expected {
        if exp == "selected=true" && !state.selected {
            failures.push(BehaviorFailure {
                name: b.name.clone(),
                message: "expected: selected=true, actual: false".to_string(),
            });
        }
    }
}

pub(super) fn behavior_sidenav(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut sn = Sidenav;
    let mut state = SidenavState::new();
    for action_str in &b.sequence {
        if action_str == "Select(1)" {
            sn.reduce(&mut state, SidenavAction::Select(1));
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

pub(super) fn behavior_split_view(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut sv = SplitView;
    let mut state = SplitViewState::new();
    for action_str in &b.sequence {
        if action_str == "SetPosition(0.5)" {
            sv.reduce(&mut state, SplitViewAction::SetPosition(0.5));
        }
    }
    for exp in &b.expected {
        if exp == "position=0.5" && (state.position - 0.5).abs() > 0.001 {
            failures.push(BehaviorFailure {
                name: b.name.clone(),
                message: format!("expected: position=0.5, actual: {}", state.position),
            });
        }
    }
}

fn table_action(text: &str) -> Option<TableAction> {
    let (name, args) = call(text)?;
    let row = || args.trim().parse::<usize>().ok();
    let click = |shift| {
        Some(TableAction::Click {
            row: row()?,
            modifiers: Modifiers {
                shift,
                ..Modifiers::default()
            },
        })
    };
    match name {
        "SelectRow" => row().map(TableAction::SelectRow),
        "DeselectRow" => row().map(TableAction::DeselectRow),
        "Click" => click(false),
        "ShiftClick" => click(true),
        "SelectAll" => Some(TableAction::SelectAll),
        "ClearSelection" => Some(TableAction::ClearSelection),
        _ => None,
    }
}

pub(super) fn behavior_table(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let mut fail = |message: String| {
        failures.push(BehaviorFailure {
            name: b.name.clone(),
            message,
        });
    };
    let mut state = TableState::new(5);
    for text in &b.sequence {
        match table_action(text) {
            Some(action) => {
                let _ = Table.reduce(&mut state, action);
            }
            None => fail(format!("unrecognized operation: {text}")),
        }
    }
    let actual = format!(
        "selected_rows=[{}]",
        joined(state.selection.selected().iter())
    );
    for exp in &b.expected {
        if *exp != actual {
            fail(format!("expected: {exp}, actual: {actual}"));
        }
    }
}
