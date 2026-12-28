//! 挙動テストの共通部品。操作列の解析と適用・照合。

use crate::schema::{BehaviorFailure, BehaviorTest};
use contixion_core::Reducer;
use contixion_widgets::{
    ActionButtonAction, ActionGroupAction, ButtonAction, CloseButtonAction, FocusMove, Key,
    Modifiers,
};

pub(super) fn joined<T: ToString>(values: impl IntoIterator<Item = T>) -> String {
    values
        .into_iter()
        .map(|value| value.to_string())
        .collect::<Vec<_>>()
        .join(",")
}

pub(super) fn focus_move(text: &str) -> Option<FocusMove> {
    match text.trim() {
        "Up" => Some(FocusMove::Up),
        "Down" => Some(FocusMove::Down),
        "Home" => Some(FocusMove::Home),
        "End" => Some(FocusMove::End),
        _ => None,
    }
}

pub(super) fn click_modifiers(name: &str) -> Option<Modifiers> {
    let base = Modifiers::default();
    match name {
        "Click" => Some(base),
        "ShiftClick" => Some(Modifiers {
            shift: true,
            ..base
        }),
        "CtrlClick" => Some(Modifiers { ctrl: true, ..base }),
        _ => None,
    }
}

/// `Name(args)` または `Name` を名前と引数に分ける。
pub fn call(text: &str) -> Option<(&str, &str)> {
    match text.split_once('(') {
        Some((name, rest)) => Some((name, rest.strip_suffix(')')?)),
        None => Some((text, "")),
    }
}

/// `"0,2"` を添字の列にする。空文字列は空。
pub(super) fn indexes(text: &str) -> Vec<usize> {
    text.split(',')
        .filter_map(|part| part.trim().parse().ok())
        .collect()
}

pub(super) fn index_text(index: Option<usize>) -> String {
    index.map_or_else(String::new, |value| value.to_string())
}

pub(super) fn initial_flag(b: &BehaviorTest, key: &str) -> bool {
    b.initial.get(key).is_some_and(|value| value == "true")
}

pub(super) fn item_count(b: &BehaviorTest) -> usize {
    b.initial
        .get("items")
        .and_then(|value| value.parse().ok())
        .unwrap_or(0)
}

pub(super) fn disabled_items(b: &BehaviorTest) -> Vec<usize> {
    b.initial
        .get("disabled_items")
        .map_or_else(Vec::new, |value| indexes(value))
}

/// `"1,Action"` を添字と残りにする。
pub(super) fn item_args(args: &str) -> Option<(usize, &str)> {
    let (index, rest) = args.split_once(',')?;
    Some((index.trim().parse().ok()?, rest.trim()))
}

pub(super) fn flag_arg(args: &str) -> Option<bool> {
    args.trim().parse().ok()
}

pub(super) fn action_button_action(text: &str) -> Option<ActionButtonAction> {
    let (name, args) = call(text)?;
    match name {
        "SetHovered" => Some(ActionButtonAction::SetHovered(flag_arg(args)?)),
        "SetFocused" => Some(ActionButtonAction::SetFocused(flag_arg(args)?)),
        "SetActive" => Some(ActionButtonAction::SetActive(flag_arg(args)?)),
        _ => None,
    }
}

pub(super) fn button_action(text: &str) -> Option<ButtonAction> {
    let (name, args) = call(text)?;
    match name {
        "SetHovered" => Some(ButtonAction::SetHovered(flag_arg(args)?)),
        "SetFocused" => Some(ButtonAction::SetFocused(flag_arg(args)?)),
        "SetActive" => Some(ButtonAction::SetActive(flag_arg(args)?)),
        "Click" => Some(ButtonAction::Click),
        _ => None,
    }
}

pub(super) fn close_button_action(text: &str) -> Option<CloseButtonAction> {
    let (name, args) = call(text)?;
    match name {
        "SetHovered" => Some(CloseButtonAction::SetHovered(flag_arg(args)?)),
        "SetFocused" => Some(CloseButtonAction::SetFocused(flag_arg(args)?)),
        "SetActive" => Some(CloseButtonAction::SetActive(flag_arg(args)?)),
        "Click" => Some(CloseButtonAction::Click),
        _ => None,
    }
}

pub(super) fn key_named(text: &str) -> Option<Key> {
    match text.trim() {
        "ArrowLeft" => Some(Key::ArrowLeft),
        "ArrowRight" => Some(Key::ArrowRight),
        "ArrowUp" => Some(Key::ArrowUp),
        "ArrowDown" => Some(Key::ArrowDown),
        "Home" => Some(Key::Home),
        "End" => Some(Key::End),
        "Enter" => Some(Key::Enter),
        "Space" => Some(Key::Character(' ')),
        "Escape" => Some(Key::Escape),
        other => {
            let mut chars = other.chars();
            match (chars.next(), chars.next()) {
                (Some(c), None) => Some(Key::Character(c)),
                _ => None,
            }
        }
    }
}

pub(super) fn action_group_action(text: &str) -> Option<ActionGroupAction> {
    let (name, args) = call(text)?;
    match name {
        "Select" => {
            let (index, mods) = args.split_once(',').unwrap_or((args, ""));
            Some(ActionGroupAction::Select {
                index: index.trim().parse().ok()?,
                modifiers: Modifiers {
                    shift: mods.contains("shift"),
                    ctrl: mods.contains("ctrl"),
                    ..Modifiers::default()
                },
            })
        }
        "SelectAll" => Some(ActionGroupAction::SelectAll),
        "Clear" => Some(ActionGroupAction::Clear),
        "Key" => Some(ActionGroupAction::Key(key_named(args)?)),
        "Item" => {
            let (index, rest) = item_args(args)?;
            Some(ActionGroupAction::Item {
                index,
                action: action_button_action(rest)?,
            })
        }
        _ => None,
    }
}

/// 操作列 `b.sequence` を `parse` で操作へ直し、順に Reducer へ適用する。解釈できない操作は失敗にする。
pub(super) fn apply_all<R: Reducer>(
    b: &BehaviorTest,
    failures: &mut Vec<BehaviorFailure>,
    reducer: &mut R,
    state: &mut R::State,
    parse: impl Fn(&str) -> Option<R::Action>,
) {
    for text in &b.sequence {
        match parse(text) {
            Some(action) => {
                let _ = reducer.reduce(state, action);
            }
            None => failures.push(BehaviorFailure {
                name: b.name.clone(),
                message: format!("解釈できない操作: {text}"),
            }),
        }
    }
}

/// 期待値 `名前=値` を、状態から求めた `(名前, 値)` の表と照合する。
pub(super) fn check_expected(
    b: &BehaviorTest,
    failures: &mut Vec<BehaviorFailure>,
    actual: &[(&str, String)],
) {
    for exp in &b.expected {
        let matched = exp.split_once('=').is_some_and(|(name, value)| {
            actual
                .iter()
                .any(|(key, found)| *key == name.trim() && found == value.trim())
        });
        if !matched {
            failures.push(BehaviorFailure {
                name: b.name.clone(),
                message: format!("期待値: {exp}, 実際: {actual:?}"),
            });
        }
    }
}
