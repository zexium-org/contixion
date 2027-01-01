//! Hover, tracking and focus for `Widgets`.

use super::*;
use contixion_input::{ImeEvent, TextInputAction};

pub(super) fn hover_all<W: Widgets + ?Sized>(app: &mut W, hot: Option<W::Slot>) {
    for &slot in <W::Slot as SlotKey>::ALL {
        if let Some(widget) = app.widget_mut(slot) {
            widget.hover(hot == Some(slot));
        }
    }
}

pub(super) fn hover_items<W: Widgets + ?Sized>(
    app: &mut W,
    hot: Option<W::Slot>,
    item: Option<usize>,
) {
    for &slot in <W::Slot as SlotKey>::ALL {
        let at = if hot == Some(slot) { item } else { None };
        if let Some(widget) = app.widget_mut(slot) {
            widget.hover_item(at);
        }
    }
}

pub(super) fn track<W: Widgets + ?Sized>(app: &mut W, hit: Option<Hit<W::Slot>>) {
    let hot = hit.map(|hit| hit.slot);
    let item = hit.and_then(|hit| hit.item);
    let changed = app.ui().hot != hot;
    let ui = app.ui_mut();
    ui.hot = hot;
    ui.hot_item = item;
    if changed {
        app.hover_all(hot);
    }
    app.hover_items(hot, item);
}

pub(super) fn set_focus<W: Widgets + ?Sized>(app: &mut W, next: Option<W::Slot>) -> bool {
    let old = app.ui().focus;
    if old == next {
        return false;
    }
    if let Some(slot) = old {
        app.focus_widget(slot, false);
    }
    if let Some(slot) = next {
        app.focus_widget(slot, true);
    }
    app.ui_mut().focus = next;
    true
}

pub(super) fn focus_widget<W: Widgets + ?Sized>(app: &mut W, slot: W::Slot, on: bool) {
    if !on && slot.can(Capability::Ime) {
        app.send_text(slot, TextInputAction::Ime(ImeEvent::Disabled));
    }
    if let Some(group) = app.group_mut(slot) {
        if !on {
            group.focused_index = None;
        }
    } else if (slot.can(Capability::Text) || slot.can(Capability::Keys))
        && let Some(widget) = app.interactive_mut(slot)
    {
        widget.set_focused(on);
    }
}

pub(super) fn press_focus_target<W: Widgets + ?Sized>(
    app: &W,
    hit: Option<Hit<W::Slot>>,
) -> Option<Option<W::Slot>> {
    match hit.filter(|hit| app.takes_focus(hit.slot)) {
        None => Some(None),
        Some(hit) if app.holds_focus(hit.slot) || hit.item.is_some() => Some(Some(hit.slot)),
        Some(_) => None,
    }
}
