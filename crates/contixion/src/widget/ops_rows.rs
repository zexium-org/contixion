//! Row, file and internal drag handling for `Widgets`.

use super::*;
use crate::item::{VIRTUAL_SCROLL, is_disclosure, row_of};
use crate::virtual_list::{Followup, Release};
use crate::widgets::FILES;
use crate::widgets::ScrollViewAction;
use crate::widgets::host::{DRAG_THRESHOLD, edge_scroll};
use contixion_input::Input;
use std::path::PathBuf;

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

pub(super) fn tick_row_drag<W: Widgets + ?Sized>(app: &mut W, seconds: f32, max_speed: f32) {
    if let Some(slot) = app.ui().hot.filter(|slot| slot.can(Capability::Virtual))
        && app.ui().drag.active()
    {
        app.edge_scroll_rows(slot, seconds, max_speed);
    }
}

pub(super) fn file_hover<W: Widgets + ?Sized>(app: &mut W, on: bool) {
    visit_drop_targets(app, |_, target| {
        if on && target.accepts(FILES) {
            target.drag_enter(FILES);
        } else {
            target.drag_leave();
        }
    });
}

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

pub(super) fn finish_row_drag<W: Widgets + ?Sized>(app: &mut W) -> Option<DragEnd<W::Slot>> {
    let release = app.ui_mut().drag.finish()?;
    let end = match release {
        Release::Click => None,
        Release::Dropped(payload) => land_drag(app, payload),
    };
    visit_drop_targets(app, |_, target| target.drag_leave());
    end
}
