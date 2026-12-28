//! キー入力の解釈と内部ドラッグの配送。

use super::*;
use crate::item::VIRTUAL_SCROLL;
use crate::widgets::host::DragPayload;
use crate::widgets::{ScrollAxis, ScrollDir, ScrollViewAction};
use contixion_input::{Input, Key};

/// `Input` が単独のキーなら `Key`。半角空白の文字入力は `Key::Character(' ')` として扱う。
#[must_use]
pub fn space_key(input: &Input) -> Option<Key> {
    match input {
        Input::Key { key, .. } => Some(*key),
        Input::Text(text) if text == " " => Some(Key::Character(' ')),
        _ => None,
    }
}

/// 矢印・Page キー `key` の、`axis` 方向の `ScrollViewAction`。
#[must_use]
pub const fn scroll_key_action(key: Key, axis: ScrollAxis) -> Option<ScrollViewAction> {
    Some(match key {
        Key::ArrowUp => ScrollViewAction::Step {
            axis,
            dir: ScrollDir::Backward,
        },
        Key::ArrowDown => ScrollViewAction::Step {
            axis,
            dir: ScrollDir::Forward,
        },
        Key::PageUp => ScrollViewAction::Page {
            axis,
            dir: ScrollDir::Backward,
        },
        Key::PageDown => ScrollViewAction::Page {
            axis,
            dir: ScrollDir::Forward,
        },
        _ => return None,
    })
}

/// `chain` を先頭から順に試し、入力を消費した最初のもので止める。
pub fn first_consumed<T>(
    host: &mut T,
    input: &Input,
    chain: &[fn(&mut T, &Input) -> bool],
) -> bool {
    chain.iter().any(|handler| handler(host, input))
}

/// 荷を受ける全部品へ `visit` を呼ぶ。
pub(super) fn visit_drop_targets<W: Widgets + ?Sized>(
    host: &mut W,
    mut visit: impl FnMut(W::Slot, &mut dyn DropTarget),
) {
    for &slot in <W::Slot as SlotKey>::ALL {
        if let Some(target) = host.widget_mut(slot).and_then(Widget::drop_target) {
            visit(slot, target);
        }
    }
}

/// ポインタの下で `payload` が落ちた先。荷を受ける部品なら `drop_in` まで行う。
pub(super) fn land_drag<W: Widgets + ?Sized>(
    host: &mut W,
    payload: DragPayload,
) -> Option<DragEnd<W::Slot>> {
    let slot = host.ui().hot?;
    if let Some(target) = host.widget_mut(slot).and_then(Widget::drop_target) {
        if !target.accepts(payload.kind) {
            return None;
        }
        target.drop_in(payload.kind);
        return Some(DragEnd::Accepted { slot, payload });
    }
    let target = host.ui().hot_item.filter(|&item| item < VIRTUAL_SCROLL)?;
    host.widget_mut(slot)
        .is_some_and(|widget| widget.rows().is_some())
        .then_some(DragEnd::OverRow {
            slot,
            target,
            payload,
        })
}
