//! `Widgets` の層・メニュー・選択グループのキー操作の実体。

use super::*;
use crate::item::popup_item;
use crate::widgets::ActionGroupAction;
use contixion_input::{Input, Key};

/// 開閉の状態を、層へ反映する。新しく開いた面は最前面へ置く。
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

/// `hit` が属する層。トリガー自身も含める (押下で開閉を切り替えるため)。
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

/// 外側の押下で、重なりの規則が閉じた層の面を閉じる。
pub(super) fn dismiss_outside<W: Widgets + ?Sized>(app: &mut W, hit: Option<Hit<W::Slot>>) {
    let inside = hit.and_then(|hit| app.layer_of(hit));
    let closed = app.ui_mut().layers.host.dismiss_outside(inside);
    for id in closed {
        if let Some(slot) = app.ui().layers.slot_of(id) {
            app.close_surface(slot);
        }
    }
}

/// メニューの操作の後始末。実行された項目を控え、層を同期する。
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

/// 開いているメニュー、またはキー操作中の面へキーを送る。消費したら `true`。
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

/// メニューの面の項目へのホバー。引き金の項目は面へ伝える。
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

/// 副ボタンの押下。外側を閉じ、ポインタの位置で開く面があれば開く。
pub(super) fn press_secondary<W: Widgets + ?Sized>(app: &mut W, hit: Option<Hit<W::Slot>>) {
    app.dismiss_outside(hit);
    if let Some(hit) = hit.filter(|hit| hit.item.is_none()) {
        let at = app.ui().pointer_at();
        app.open_surface(hit.slot, at);
    }
    app.sync_layers();
}

/// `slot` の面を、論理 px の位置 `at` で開いて最前面へ置く。
pub(super) fn open_surface<W: Widgets + ?Sized>(app: &mut W, slot: W::Slot, at: [f32; 2]) {
    if let Some(surface) = app.surface_mut(slot) {
        surface.open_at(at);
    }
    app.sync_layers();
}

/// 全ての層の面を閉じ、キー操作を解除する。
pub(super) fn close_layers<W: Widgets + ?Sized>(app: &mut W) {
    for slot in app.ui().layers.slots().to_vec() {
        app.close_surface(slot);
    }
    app.ui_mut().layers.reset();
}

/// キー操作で受ける面へ、キーを送り始める。
pub(super) fn arm_keyboard<W: Widgets + ?Sized>(app: &mut W) {
    let Some(slot) = app.ui().layers.keyboard() else {
        return;
    };
    app.ui_mut().layers.armed = true;
    if let Some(surface) = app.surface_mut(slot) {
        surface.focus_first();
    }
}

/// フォーカス中の選択グループへ roving focus のキーを送る。消費したら `true`。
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
