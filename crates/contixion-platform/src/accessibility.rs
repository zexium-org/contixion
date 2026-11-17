//! `TextInputState` から AccessKit のツリーを生成し、スクリーンリーダーの要求を Action へ変換する。
//!
//! ツリー: Window → `TextInput` → `TextRun`。`TextRun` の文字は書記素クラスタ単位。

use accesskit::{
    Action, ActionData, ActionRequest, Node, NodeId, Rect, Role, TextPosition, TextSelection,
    TreeId, TreeInfo, TreeUpdate,
};
use unicode_segmentation::UnicodeSegmentation;

use contixion_input::{TextInputAction, TextInputState, boundary_at_or_before};

const WINDOW: NodeId = NodeId(0);
const FIELD: NodeId = NodeId(1);
const RUN: NodeId = NodeId(2);

pub struct TextField<'a> {
    pub label: &'a str,
    /// [x0, y0, x1, y1] (物理 px、ウィンドウ内)。
    pub bounds: [f32; 4],
    pub focused: bool,
}

fn rect(bounds: [f32; 4]) -> Rect {
    Rect {
        x0: f64::from(bounds[0]),
        y0: f64::from(bounds[1]),
        x1: f64::from(bounds[2]),
        y1: f64::from(bounds[3]),
    }
}

/// 書記素クラスタごとの UTF-8 バイト数。255 バイトを超える 1 クラスタは scalar value 単位に分ける。
/// scalar value の UTF-8 バイト数は 1..=4 のため、`u8` への変換は常に成功する。
fn character_lengths(text: &str) -> Vec<u8> {
    let mut out = Vec::new();
    for grapheme in text.graphemes(true) {
        if let Ok(length) = u8::try_from(grapheme.len()) {
            out.push(length);
        } else {
            out.extend(
                grapheme
                    .chars()
                    .filter_map(|c| u8::try_from(c.len_utf8()).ok()),
            );
        }
    }
    out
}

/// 単語境界 (UAX #29) の開始位置 (文字単位)。AccessKit の値は `u8` のため、255 を超える開始位置は含めない。
fn word_starts(text: &str) -> Vec<u8> {
    let mut out = Vec::new();
    let mut index = 0usize;
    for word in text.split_word_bounds() {
        let Ok(start) = u8::try_from(index) else {
            break;
        };
        out.push(start);
        index += word.graphemes(true).count();
    }
    out
}

fn character_index(text: &str, offset: usize) -> usize {
    let offset = boundary_at_or_before(text, offset);
    text.get(..offset)
        .unwrap_or_default()
        .graphemes(true)
        .count()
}

fn byte_offset(text: &str, character_index: usize) -> usize {
    text.grapheme_indices(true)
        .nth(character_index)
        .map_or(text.len(), |(start, _)| start)
}

#[must_use]
pub fn text_field_tree(field: &TextField<'_>, state: &TextInputState) -> TreeUpdate {
    let bounds = rect(field.bounds);

    let mut run = Node::new(Role::TextRun);
    run.set_value(state.text.as_str());
    run.set_character_lengths(character_lengths(&state.text));
    run.set_word_starts(word_starts(&state.text));
    run.set_bounds(bounds);

    let position = |offset: usize| TextPosition {
        node: RUN,
        character_index: character_index(&state.text, offset),
    };
    let mut input = Node::new(Role::TextInput);
    input.set_label(field.label);
    input.set_value(state.text.as_str());
    input.set_bounds(bounds);
    input.add_action(Action::Focus);
    input.add_action(Action::SetTextSelection);
    input.add_action(Action::ReplaceSelectedText);
    input.set_text_selection(TextSelection {
        anchor: position(state.anchor),
        focus: position(state.cursor),
    });
    input.push_child(RUN);

    let mut window = Node::new(Role::Window);
    window.push_child(FIELD);

    TreeUpdate {
        nodes: vec![(WINDOW, window), (FIELD, input), (RUN, run)],
        tree: Some(TreeInfo::new(WINDOW)),
        tree_id: TreeId::ROOT,
        focus: if field.focused { FIELD } else { WINDOW },
    }
}

/// スクリーンリーダーの要求を `TextInputAction` の列へ変換する。対象外の要求は空列。
#[must_use]
pub fn actions_for_request(
    request: &ActionRequest,
    state: &TextInputState,
) -> Vec<TextInputAction> {
    if request.target_node != FIELD && request.target_node != RUN {
        return Vec::new();
    }
    match (&request.action, &request.data) {
        (Action::SetTextSelection, Some(ActionData::SetTextSelection(selection))) => {
            let at = |p: &TextPosition| byte_offset(&state.text, p.character_index);
            vec![
                TextInputAction::SetCursor {
                    index: at(&selection.anchor),
                    extend: false,
                },
                TextInputAction::SetCursor {
                    index: at(&selection.focus),
                    extend: true,
                },
            ]
        }
        (Action::ReplaceSelectedText, Some(ActionData::Value(text))) => {
            vec![TextInputAction::Insert(text.to_string())]
        }
        _ => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use contixion_core::Reducer;

    use super::*;
    use contixion_input::{ImeEvent, TextInput};

    fn state(text: &str, anchor: usize, cursor: usize) -> TextInputState {
        TextInputState {
            text: text.into(),
            anchor,
            cursor,
            ..TextInputState::default()
        }
    }

    /// 該当ノードがなければ `Role::Unknown` のノードを返す。以降の検証が失敗する。
    fn node(update: &TreeUpdate, id: NodeId) -> Node {
        update
            .nodes
            .iter()
            .find(|(i, _)| *i == id)
            .map_or_else(|| Node::new(Role::Unknown), |(_, n)| n.clone())
    }

    fn field(focused: bool) -> TextField<'static> {
        TextField {
            label: "名前",
            bounds: [10.0, 20.0, 210.0, 56.0],
            focused,
        }
    }

    #[test]
    fn tree_roles_name_value_and_focus() {
        let update = text_field_tree(&field(true), &state("abc", 0, 0));
        assert_eq!(update.tree.as_ref().map(|t| t.root), Some(WINDOW));
        assert_eq!(update.tree_id, TreeId::ROOT);
        assert_eq!(update.focus, FIELD);
        assert_eq!(node(&update, WINDOW).role(), Role::Window);
        assert_eq!(node(&update, WINDOW).children(), [FIELD]);
        let input = node(&update, FIELD);
        assert_eq!(input.role(), Role::TextInput);
        assert_eq!(input.label(), Some("名前"));
        assert_eq!(input.value(), Some("abc"));
        assert_eq!(input.children(), [RUN]);
        assert_eq!(
            input.bounds(),
            Some(Rect {
                x0: 10.0,
                y0: 20.0,
                x1: 210.0,
                y1: 56.0,
            })
        );
        assert!(input.supports_action(Action::Focus));
        assert!(input.supports_action(Action::SetTextSelection));
        assert_eq!(node(&update, RUN).role(), Role::TextRun);
        assert_eq!(
            text_field_tree(&field(false), &state("", 0, 0)).focus,
            WINDOW
        );
    }

    #[test]
    fn run_lengths_follow_grapheme_clusters_and_word_starts() {
        let update = text_field_tree(&field(true), &state("a日e\u{301} 🇯🇵", 0, 0));
        let run = node(&update, RUN);
        assert_eq!(run.character_lengths(), [1, 3, 3, 1, 8]);
        assert_eq!(run.word_starts(), [0, 1, 2, 3, 4]);
        let total: usize = run
            .character_lengths()
            .iter()
            .map(|l| usize::from(*l))
            .sum();
        assert_eq!(total, run.value().map_or(0, str::len));
    }

    #[test]
    fn word_starts_stop_at_the_u8_limit() {
        let text = "a ".repeat(200);
        let update = text_field_tree(&field(true), &state(&text, 0, 0));
        let run = node(&update, RUN);
        let starts = run.word_starts();
        assert_eq!(starts.len(), 256);
        assert_eq!(starts.get(255), Some(&255));
    }

    #[test]
    fn oversized_cluster_is_split_into_scalar_values() {
        let zalgo = format!("a{}", "\u{301}".repeat(200));
        let update = text_field_tree(&field(true), &state(&zalgo, 0, 0));
        let run = node(&update, RUN);
        let total: usize = run
            .character_lengths()
            .iter()
            .map(|l| usize::from(*l))
            .sum();
        assert_eq!(total, zalgo.len());
    }

    #[test]
    fn selection_uses_character_indices() {
        let update = text_field_tree(&field(true), &state("a日b", 1, 4));
        let selection = node(&update, FIELD).text_selection().copied();
        assert_eq!(
            selection,
            Some(TextSelection {
                anchor: TextPosition {
                    node: RUN,
                    character_index: 1,
                },
                focus: TextPosition {
                    node: RUN,
                    character_index: 2,
                },
            })
        );
    }

    #[test]
    fn value_excludes_the_preedit() {
        let mut s = state("ab", 2, 2);
        TextInput.reduce(
            &mut s,
            TextInputAction::Ime(ImeEvent::Preedit {
                text: "に".into(),
                cursor: None,
            }),
        );
        let update = text_field_tree(&field(true), &s);
        assert_eq!(node(&update, FIELD).value(), Some("ab"));
    }

    #[test]
    fn set_text_selection_request_maps_to_cursor_actions() {
        let s = state("a日b", 0, 0);
        let request = ActionRequest {
            action: Action::SetTextSelection,
            target_tree: TreeId::ROOT,
            target_node: FIELD,
            data: Some(ActionData::SetTextSelection(TextSelection {
                anchor: TextPosition {
                    node: RUN,
                    character_index: 1,
                },
                focus: TextPosition {
                    node: RUN,
                    character_index: 3,
                },
            })),
        };
        assert_eq!(
            actions_for_request(&request, &s),
            [
                TextInputAction::SetCursor {
                    index: 1,
                    extend: false,
                },
                TextInputAction::SetCursor {
                    index: 5,
                    extend: true,
                },
            ]
        );
    }

    #[test]
    fn replace_selected_text_request_maps_to_insert() {
        let request = ActionRequest {
            action: Action::ReplaceSelectedText,
            target_tree: TreeId::ROOT,
            target_node: FIELD,
            data: Some(ActionData::Value("x".into())),
        };
        assert_eq!(
            actions_for_request(&request, &state("", 0, 0)),
            [TextInputAction::Insert("x".into())]
        );
    }

    #[test]
    fn unsupported_requests_map_to_nothing() {
        let focus = ActionRequest {
            action: Action::Focus,
            target_tree: TreeId::ROOT,
            target_node: FIELD,
            data: None,
        };
        let other_node = ActionRequest {
            action: Action::ReplaceSelectedText,
            target_tree: TreeId::ROOT,
            target_node: WINDOW,
            data: Some(ActionData::Value("x".into())),
        };
        assert_eq!(actions_for_request(&focus, &state("", 0, 0)), Vec::new());
        assert_eq!(
            actions_for_request(&other_node, &state("", 0, 0)),
            Vec::new()
        );
    }
}
