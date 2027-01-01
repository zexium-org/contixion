//! Layer, menu and selection group key handling for `Widgets`.

use super::*;
use crate::item::popup_item;
use crate::widgets::ActionGroupAction;
use contixion_input::{Input, Key};

pub(super) fn sync_layers<W: Widgets + ?Sized>(app: &mut W) {
    let slots = app.ui().layers.slots().to_vec();
    let states: Vec<(u32, bool)> = slots
        .into_iter()
        .filter_map(|slot| {
            let id = app.ui().layers.id_of(slot)?;
            Some((id, app.surface_mut(slot).is_some_and(|s| s.is_open())))
        })
        .collect();
    app.ui_mut().layers.host.sync(states);
}

pub(super) fn layer_of<W: Widgets + ?Sized>(app: &mut W, hit: Hit<W::Slot>) -> Option<u32> {
    let id = app.ui().layers.id_of(hit.slot)?;
    app.surface_mut(hit.slot)
        .filter(|surface| surface.owns(hit.item))
        .map(|_| id)
}

pub(super) fn close_surface<W: Widgets + ?Sized>(app: &mut W, slot: W::Slot) {
    if let Some(surface) = app.surface_mut(slot) {
        surface.close();
    }
}

pub(super) fn dismiss_outside<W: Widgets + ?Sized>(app: &mut W, hit: Option<Hit<W::Slot>>) {
    let inside = hit.and_then(|hit| app.layer_of(hit));
    let closed = app.ui_mut().layers.host.dismiss_outside(inside);
    for id in closed {
        if let Some(slot) = app.ui().layers.slot_of(id) {
            app.close_surface(slot);
        }
    }
}

pub(super) fn after_menu<W: Widgets + ?Sized>(app: &mut W) {
    let slots = app.ui().layers.slots().to_vec();
    let picked = slots
        .into_iter()
        .find_map(|slot| Some((slot, app.surface_mut(slot)?.take_pick()?)));
    if let Some((slot, pick)) = picked {
        let layers = &mut app.ui_mut().layers;
        layers.log = pick.label;
        layers.picked = Some((slot, pick.path));
    }
    app.sync_layers();
}

pub(super) fn menu_key<W: Widgets + ?Sized>(app: &mut W, input: &Input) -> bool {
    let key = match input {
        Input::Key { key, .. } => *key,
        Input::Text(text) => match (text.chars().next(), text.chars().count()) {
            (Some(c), 1) => Key::Character(c.to_ascii_lowercase()),
            _ => return false,
        },
        _ => return false,
    };
    let layers = &app.ui().layers;
    let front = layers.host.frontmost().and_then(|id| layers.slot_of(id));
    let keyboard = layers.keyboard().filter(|_| layers.armed);
    let Some(slot) = front.or(keyboard) else {
        return false;
    };
    if let Some(surface) = app.surface_mut(slot) {
        surface.key(key);
    }
    let closed = !app.surface_mut(slot).is_some_and(|s| s.is_open());
    if app.ui().layers.keyboard() == Some(slot) && closed && key == Key::Escape {
        app.ui_mut().layers.armed = false;
        if let Some(surface) = app.surface_mut(slot) {
            surface.release_key();
        }
    }
    app.after_menu();
    true
}

pub(super) fn hover_menus<W: Widgets + ?Sized>(app: &mut W, hit: Option<Hit<W::Slot>>) {
    let Some(Hit {
        slot,
        item: Some(item),
        ..
    }) = hit
    else {
        return;
    };
    if let Some(surface) = app.surface_mut(slot) {
        match popup_item(Some(item)) {
            Some((level, index)) => surface.hover(level, index),
            None => surface.hover_trigger(item),
        }
    }
}

pub(super) fn activate_menu<W: Widgets + ?Sized>(app: &mut W, hit: Hit<W::Slot>) {
    if let Some(surface) = app.surface_mut(hit.slot) {
        match popup_item(hit.item) {
            Some((level, index)) => surface.activate(level, index),
            None => surface.press_trigger(hit.item),
        }
    }
    app.after_menu();
}

pub(super) fn press_secondary<W: Widgets + ?Sized>(app: &mut W, hit: Option<Hit<W::Slot>>) {
    app.dismiss_outside(hit);
    if let Some(hit) = hit.filter(|hit| hit.item.is_none()) {
        let at = app.ui().pointer_at();
        app.open_surface(hit.slot, at);
    }
    app.sync_layers();
}

pub(super) fn open_surface<W: Widgets + ?Sized>(app: &mut W, slot: W::Slot, at: [f32; 2]) {
    if let Some(surface) = app.surface_mut(slot) {
        surface.open_at(at);
    }
    app.sync_layers();
}

pub(super) fn close_layers<W: Widgets + ?Sized>(app: &mut W) {
    for slot in app.ui().layers.slots().to_vec() {
        app.close_surface(slot);
    }
    app.ui_mut().layers.reset();
}

pub(super) fn arm_keyboard<W: Widgets + ?Sized>(app: &mut W) {
    let Some(slot) = app.ui().layers.keyboard() else {
        return;
    };
    app.ui_mut().layers.armed = true;
    if let Some(surface) = app.surface_mut(slot) {
        surface.focus_first();
    }
}

pub(super) fn group_key<W: Widgets + ?Sized>(
    app: &mut W,
    focus: Option<W::Slot>,
    input: &Input,
) -> bool {
    let Some(key) = space_key(input) else {
        return false;
    };
    if !matches!(
        key,
        Key::ArrowLeft | Key::ArrowRight | Key::Home | Key::End | Key::Enter | Key::Character(' ')
    ) {
        return false;
    }
    let Some(group) = focus.and_then(|slot| app.group_mut(slot)) else {
        return false;
    };
    group.send(ActionGroupAction::Key(key));
    true
}
