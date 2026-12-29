//! `Widgets` の対象化・候補の面・押下配送の実体。

use super::*;
use crate::popup::Popups;
use crate::widgets::ActionGroupAction;
use crate::widgets::View;

/// ウィジェット全体と、項目ごとの子 (`Widget::item_children`) をヒット対象にする。
pub(super) fn target_widget<W: Widgets + ?Sized>(app: &W, slot: W::Slot, widget: View) -> View {
    let mut widget = widget.target(WidgetId::new(slot, None).tag());
    if let Some(state) = app.widget(slot) {
        state.tag_items(&mut widget, &|item| WidgetId::new(slot, item).tag());
    }
    widget
}

/// `slot` のカード `card` と、その中のウィジェット `widget` をヒット対象にする。
/// `Capability::Card` の種類はカード全体が対象で、それ以外はウィジェットが対象 (`target_widget`)。
pub(super) fn target_card<W: Widgets + ?Sized>(
    app: &W,
    slot: W::Slot,
    card: View,
    widget: View,
) -> (View, View) {
    if slot.can(Capability::Card) {
        (card.target(WidgetId::new(slot, None).tag()), widget)
    } else {
        (card, app.target_widget(slot, widget))
    }
}

/// 開いているメニューの面と候補の面の複製を、基準の矩形とともに集める。基準は直前のフレームの矩形。
pub(super) fn popups<W: Widgets + ?Sized>(app: &mut W) -> Popups<W::Slot> {
    <W::Slot as SlotKey>::ALL
        .iter()
        .filter_map(|&slot| {
            let dropdown = app.dropdown_open(slot);
            let anchor = dropdown
                .then(|| app.widget(slot)?.dropdown()?.anchor_item())
                .flatten();
            let surface = app.surface_mut(slot)?;
            if !(dropdown || surface.is_present()) {
                return None;
            }
            let item = surface.anchor_item().or(anchor);
            let popup = surface.popup()?;
            Some((slot, app.ui().anchor_of(slot, item), popup))
        })
        .collect()
}

/// `slot` を、ポインタ位置 `point` の値へ動かす。値を決める領域は `Draggable::area_item` が指す。
pub(super) fn drag_widget<W: Widgets + ?Sized>(
    app: &mut W,
    slot: W::Slot,
    point: [f32; 2],
    scale: crate::tokens::Scale,
) {
    let Some(item) = app.draggable_mut(slot).map(|widget| widget.area_item()) else {
        return;
    };
    let Some(area) = app.ui().rect_of(slot, item) else {
        return;
    };
    if let Some(widget) = app.draggable_mut(slot) {
        widget.drag_to(area, point, scale);
    }
}

/// 押下の配送。性質から、候補の欄・項目・メニュー・行・切替の順に振り分ける。
/// 状態で完結しない分は、アプリへの出来事として返す。
pub(super) fn press_item<W: Widgets + ?Sized>(
    app: &mut W,
    hit: Hit<W::Slot>,
) -> Option<PointerEvent<W::Slot>> {
    let slot = hit.slot;
    if slot.can(Capability::Virtual) {
        return Some(PointerEvent::Rows(hit));
    }
    if app
        .widget(slot)
        .is_some_and(|widget| widget.dropdown().is_some())
    {
        app.toggle_dropdown(slot);
        return None;
    }
    if app.has_items(slot) {
        match hit.item {
            Some(ordinal) => {
                let modifiers = app.shift_modifiers();
                if !app.select_ordinal(slot, ordinal)
                    && let Some(group) = app.group_mut(slot)
                {
                    group.send(ActionGroupAction::Select {
                        index: ordinal,
                        modifiers,
                    });
                }
            }
            None => {
                app.activate_widget(slot);
            }
        }
        return Some(PointerEvent::Item {
            slot,
            item: hit.item,
        });
    }
    if app.surface_mut(slot).is_some() {
        app.activate_menu(hit);
        return None;
    }
    app.activate_widget(slot)
        .then_some(PointerEvent::Activated(slot))
}

/// 候補の面の項目 `index` を選び、欄へ確定する。
pub(super) fn select_dropdown<W: Widgets + ?Sized>(app: &mut W, slot: W::Slot, index: usize) {
    let Some(menu) = app.menu_mut(slot) else {
        return;
    };
    menu.activate(0, index);
    let Some(pick) = menu.take_pick() else {
        return;
    };
    if let Some(dropdown) = app.widget_mut(slot).and_then(Widget::dropdown_mut) {
        dropdown.commit(pick.label);
    }
}

/// 開いている候補の面のうち、`inside` の外にあるものを閉じる。
pub(super) fn dismiss_dropdowns<W: Widgets + ?Sized>(app: &mut W, inside: Option<W::Slot>) {
    for &slot in <W::Slot as SlotKey>::ALL {
        if app.dropdown_open(slot) && inside != Some(slot) {
            app.toggle_dropdown(slot);
        }
    }
}
