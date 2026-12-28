use super::*;

/// `index` 以前で最大の書記素クラスタ境界。
#[must_use]
pub fn boundary_at_or_before(text: &str, index: usize) -> usize {
    if index >= text.len() {
        return text.len();
    }
    text.grapheme_indices(true)
        .map(|(start, _)| start)
        .take_while(|start| *start <= index)
        .last()
        .unwrap_or(0)
}

pub(super) fn previous_boundary(text: &str, index: usize) -> usize {
    let index = boundary_at_or_before(text, index);
    text.get(..index)
        .unwrap_or_default()
        .grapheme_indices(true)
        .next_back()
        .map_or(0, |(start, _)| start)
}

pub(super) fn next_boundary(text: &str, index: usize) -> usize {
    let index = boundary_at_or_before(text, index);
    text.get(index..)
        .unwrap_or_default()
        .graphemes(true)
        .next()
        .map_or(text.len(), |g| index + g.len())
}

/// 入力を Action へ変換する。`ImeEvent` はそのまま、`Key`・`Text` は編集操作へ。
///
/// `multiline` のとき Enter (Ctrl・Command なし) は改行の挿入。ArrowUp・ArrowDown と、行内の Home・End は
/// 行の折り返しを知るホストが `LineMap` で添字へ変換して送るため、ここでは `None` (Home・End は本文全体の端)。
#[must_use]
pub fn action_for(input: &Input, multiline: bool) -> Option<TextInputAction> {
    use TextInputAction::{
        DeleteBackward, DeleteForward, Ime, Insert, MoveEnd, MoveHome, MoveLeft, MoveRight,
        SelectAll,
    };
    match input {
        Input::Ime(event) => Some(Ime(event.clone())),
        Input::Text(text) => Some(Insert(text.clone())),
        Input::Key { key, modifiers } => {
            let extend = modifiers.shift;
            match key {
                Key::ArrowLeft => Some(MoveLeft { extend }),
                Key::ArrowRight => Some(MoveRight { extend }),
                Key::Home => Some(MoveHome { extend }),
                Key::End => Some(MoveEnd { extend }),
                Key::Backspace => Some(DeleteBackward),
                Key::Delete => Some(DeleteForward),
                Key::Enter if multiline && !modifiers.command() => Some(Insert("\n".into())),
                Key::Character('a') if modifiers.command() => Some(SelectAll),
                _ => None,
            }
        }
        _ => None,
    }
}

pub struct TextInput;

impl Reducer for TextInput {
    type State = TextInputState;
    type Action = TextInputAction;

    fn reduce(
        &mut self,
        state: &mut TextInputState,
        action: TextInputAction,
    ) -> Effect<TextInputAction> {
        state.apply(action);
        Effect::none()
    }
}
