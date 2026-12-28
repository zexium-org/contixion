//! `Widgets` の行・ファイル・内部ドラッグの実体。

use super::*;
use crate::item::{VIRTUAL_SCROLL, is_disclosure, row_of};
use crate::virtual_list::{Followup, Release};
use crate::widgets::FILES;
use crate::widgets::ScrollViewAction;
use crate::widgets::host::{DRAG_THRESHOLD, edge_scroll};
use contixion_input::Input;
use std::path::PathBuf;

/// 行 (または開閉記号) の押下。行を持たない `hit` は何もしない。
pub(super) fn click_row<W: Widgets + ?Sized>(app: &mut W, hit: Hit<W::Slot>) -> Followup {
    let modifiers = app.shift_modifiers();
    let Some(item) = hit.item.filter(|&item| item < VIRTUAL_SCROLL) else {
        return Followup::None;
    };
    let (Some(id), Some(rows)) = (
        row_of(item),
        app.widget_mut(hit.slot).and_then(Widget::rows),
    ) else {
        return Followup::None;
    };
    if is_disclosure(item) {
        rows.toggle(id)
    } else {
        rows.click(id, modifiers)
    }
}

/// フォーカス中のリストへキーを送る。消費しなければ `None`。
pub(super) fn key_rows<W: Widgets + ?Sized>(
    app: &mut W,
    slot: W::Slot,
    input: &Input,
) -> Option<Followup> {
    let key = space_key(input)?;
    app.widget_mut(slot)?.rows()?.key(key)
}

pub(super) fn reveal_rows<W: Widgets + ?Sized>(
    app: &mut W,
    slot: W::Slot,
    scale: crate::tokens::Scale,
) {
    if let Some(rows) = app.widget_mut(slot).and_then(Widget::rows) {
        rows.reveal(scale);
    }
}

/// ドラッグ中のポインタが `slot` の上端・下端から 24 px 以内なら、一覧をスクロールする。
pub(super) fn edge_scroll_rows<W: Widgets + ?Sized>(
    app: &mut W,
    slot: W::Slot,
    seconds: f32,
    max_speed: f32,
) {
    let ui = app.ui();
    let Some(rect) = ui.rect_of(slot, None) else {
        return;
    };
    let (y, dpi) = (ui.pointer[1], ui.dpi);
    let top = (y - rect.y) / dpi;
    let bottom = (rect.y + rect.height - y) / dpi;
    let speed = edge_scroll(top, max_speed) - edge_scroll(bottom, max_speed);
    app.send_scroll(
        slot,
        ScrollViewAction::Wheel {
            dx: 0.0,
            dy: speed * seconds,
        },
    );
}

/// 内部ドラッグ中、ポインタが一覧の上にあれば、端でその一覧をスクロールする。
pub(super) fn tick_row_drag<W: Widgets + ?Sized>(app: &mut W, seconds: f32, max_speed: f32) {
    if let Some(slot) = app.ui().hot.filter(|slot| slot.can(Capability::Virtual))
        && app.ui().drag.active()
    {
        app.edge_scroll_rows(slot, seconds, max_speed);
    }
}

/// OS のファイルがウィンドウの上に入った (`true`) か、出た (`false`)。ファイルを受ける全部品へ伝える。
pub(super) fn file_hover<W: Widgets + ?Sized>(app: &mut W, on: bool) {
    visit_drop_targets(app, |_, target| {
        if on && target.accepts(FILES) {
            target.drag_enter(FILES);
        } else {
            target.drag_leave();
        }
    });
}

/// OS のファイルが落とされた。受ける部品が受理したら `paths`、なければ空を返す。
pub(super) fn file_drop<'a, W: Widgets + ?Sized>(
    app: &mut W,
    paths: &'a [PathBuf],
) -> &'a [PathBuf] {
    let mut accepted = false;
    visit_drop_targets(app, |_, target| {
        accepted |= target.accepts(FILES);
        target.drop_in(FILES);
    });
    if accepted { paths } else { &[] }
}

/// 行 `hit` の押下で、種類 `kind` の内部ドラッグの候補を作る。行を持たない `hit` は何もしない。
/// 開始は `advance_row_drag` が移動量で決める。
pub(super) fn begin_row_drag<W: Widgets + ?Sized>(app: &mut W, hit: Hit<W::Slot>, kind: u32) {
    let Some(item) = hit.item.filter(|&item| item < VIRTUAL_SCROLL) else {
        return;
    };
    if app.widget_mut(hit.slot).and_then(Widget::rows).is_none() {
        return;
    }
    let ui = app.ui_mut();
    let (pointer, threshold) = (ui.pointer, DRAG_THRESHOLD * ui.dpi);
    ui.drag.begin(kind, item, pointer, threshold);
}

/// ポインタの移動を内部ドラッグへ伝える。ドラッグ中は、ポインタの下で荷を受ける部品だけを `drag_over` にする。
pub(super) fn advance_row_drag<W: Widgets + ?Sized>(app: &mut W) {
    let ui = app.ui_mut();
    let pointer = ui.pointer;
    let Some(kind) = ui.drag.moved(pointer) else {
        return;
    };
    let hot = ui.hot;
    visit_drop_targets(app, |slot, target| {
        if Some(slot) == hot && target.accepts(kind) {
            target.drag_enter(kind);
        } else {
            target.drag_leave();
        }
    });
}

/// 解放で内部ドラッグを終える。ドラッグとして離したときだけ落とし先を返し、荷を受ける部品の `drag_over` は全て解く。
pub(super) fn finish_row_drag<W: Widgets + ?Sized>(app: &mut W) -> Option<DragEnd<W::Slot>> {
    let release = app.ui_mut().drag.finish()?;
    let end = match release {
        Release::Click => None,
        Release::Dropped(payload) => land_drag(app, payload),
    };
    visit_drop_targets(app, |_, target| target.drag_leave());
    end
}
