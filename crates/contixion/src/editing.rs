//! Text field editing: focus, caret, scrolling, multiline wrapping, IME and clipboard.
//! Only one multiline field's wrapping is kept.

use std::ops::Range;

use contixion_input::{Input, Key, TextInputAction};
use contixion_platform::blink::caret_visible;
use contixion_platform::{SystemClipboard, Window, action_for, clipboard_command, run_command};
use contixion_text::TextStyle;

use crate::item::popup_item;
use crate::shell::Chrome;
use crate::text_edit::{AreaLines, EditScroll, TextEdit, caret_boundary, ime_area};
use crate::tokens::Scale;
use crate::virtual_list::Followup;
use crate::widget::{Capability, Hit, PointerEvent, SlotKey, Widget, Widgets};
use crate::widgets::view::{self, View};
use crate::widgets::{ScrollAxes, ScrollPart, ScrollViewAction, Size};

pub struct Editing {
    pub scroll: EditScroll,
    area: AreaLines,
    area_width: f32,
    clipboard: Option<SystemClipboard>,
}

impl Default for Editing {
    fn default() -> Self {
        Self {
            scroll: EditScroll::default(),
            area: AreaLines::default(),
            area_width: 300.0,
            clipboard: None,
        }
    }
}

impl Editing {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn lines(&self) -> &[Range<usize>] {
        self.area.lines()
    }

    #[must_use]
    pub const fn width(&self) -> f32 {
        self.area_width
    }

    pub fn wheel(&mut self, action: ScrollViewAction) -> bool {
        let scrolls = self.scroll.scrolls_vertically();
        if scrolls {
            crate::widget::Dispatch::send(&mut self.scroll.scroll, action);
        }
        scrolls
    }
}

#[macro_export]
macro_rules! editor_fields {
    ($app:ty, $editing:ident, $chrome:ident, $scale:ident) => {
        impl $crate::editing::Editor for $app {
            fn editing(&self) -> &$crate::editing::Editing {
                &self.$editing
            }

            fn editing_mut(&mut self) -> &mut $crate::editing::Editing {
                &mut self.$editing
            }

            fn chrome_mut(&mut self) -> &mut $crate::shell::Chrome {
                &mut self.$chrome
            }

            fn scale(&self) -> $crate::tokens::Scale {
                self.$scale
            }
        }
    };
}

pub trait Editor: Widgets {
    fn editing(&self) -> &Editing;
    fn editing_mut(&mut self) -> &mut Editing;
    fn chrome_mut(&mut self) -> &mut Chrome;
    fn scale(&self) -> Scale;

    fn composing(&self) -> bool {
        self.ui()
            .focus
            .and_then(|slot| self.text_input(slot))
            .is_some_and(|input| input.preedit.is_some())
    }

    fn text_nodes(&self, slot: Self::Slot) -> Option<(usize, Option<usize>)> {
        Some(self.text_edit(slot)?.nodes_in(self.editing().lines()))
    }

    fn text_size(&self, slot: Self::Slot) -> Size {
        self.text_edit(slot).map_or(Size::M, TextEdit::size)
    }

    fn text_style(&self, slot: Self::Slot) -> TextStyle {
        TextStyle {
            size: view::font(self.text_size(slot), self.scale()) * self.ui().dpi,
            weight: 400.0,
        }
    }

    /// IME is enabled only while a text field has focus, so it does not swallow shortcuts.
    fn focus(&mut self, window: &Window, next: Option<Self::Slot>) {
        if !self.set_focus(next) {
            return;
        }
        if let Some(slot) = next {
            self.chrome_mut().clock.touch();
            if slot.can(Capability::Text) {
                let axes = if self.text_edit(slot).is_some_and(TextEdit::multiline) {
                    ScrollAxes::Vertical
                } else {
                    ScrollAxes::Horizontal
                };
                self.editing_mut().scroll.reset(axes);
            }
        }
        window.set_ime_allowed(next.is_some_and(|slot| slot.can(Capability::Ime)));
    }

    fn focus_on_press(&mut self, window: &Window, hit: Option<Hit<Self::Slot>>) {
        if let Some(next) = self.press_focus_target(hit) {
            self.focus(window, next);
        }
    }

    fn place_caret(&mut self, hit: Hit<Self::Slot>, x: f32, extend: bool) {
        let slot = hit.slot;
        let (Some((text_node, _)), Some(input)) = (self.text_nodes(slot), self.text_input(slot))
        else {
            return;
        };
        if input.preedit.is_some() {
            return;
        }
        let text = input.text.clone();
        let Some(origin) = self
            .ui()
            .layout
            .rects
            .get(hit.widget + text_node + 1)
            .map(|r| r.x)
        else {
            return;
        };
        let style = self.text_style(slot);
        let (fonts, shaper) = self.chrome_mut().typesetter.parts();
        let index = caret_boundary(&text, origin, x, |prefix| {
            shaper
                .shape(fonts, prefix, &style)
                .map_or(0.0, |line| line.width)
        });
        self.send_text(slot, TextInputAction::SetCursor { index, extend });
    }

    fn place_caret_area(&mut self, hit: Hit<Self::Slot>, point: [f32; 2], extend: bool) {
        let slot = hit.slot;
        let action = {
            let Some(edit) = self.text_edit(slot) else {
                return;
            };
            let (ui, editing) = (self.ui(), self.editing());
            let row = |line: usize| {
                let node = edit.line_node(editing.lines(), line)?;
                ui.layout.rects.get(hit.widget + node).copied()
            };
            editing.area.caret_at(edit.input(), row, point, extend)
        };
        if let Some(action) = action {
            self.send_text(slot, action);
        }
    }

    fn drag_caret(&mut self, hit: Hit<Self::Slot>, point @ [x, _]: [f32; 2]) {
        if self.text_edit(hit.slot).is_some_and(TextEdit::multiline) {
            self.place_caret_area(hit, point, true);
        } else {
            self.place_caret(hit, x, true);
        }
    }

    fn press_field(&mut self, window: &Window, hit: Hit<Self::Slot>) {
        self.focus(window, Some(hit.slot));
        let Some(field) = self.ui().layout.rects.get(hit.widget).copied() else {
            return;
        };
        let ([x, y], dpi, extend) = (self.ui().pointer, self.ui().dpi, self.ui().shift);
        let side = x >= 28.0f32.mul_add(-dpi, field.x + field.width);
        let upper = y < field.y + field.height / 2.0;
        if side {
            if let Some(dropdown) = self.widget_mut(hit.slot).and_then(Widget::dropdown_mut) {
                dropdown.toggle();
                return;
            }
            if self.press_side(hit.slot, upper) {
                return;
            }
        }
        if self.text_edit(hit.slot).is_some_and(TextEdit::multiline) {
            self.place_caret_area(hit, [x, y], extend);
        } else {
            self.place_caret(hit, x, extend);
        }
    }

    fn drag_hit(&mut self, hit: Hit<Self::Slot>, point: [f32; 2]) {
        if self.drag_scroll(self.scroll_hosts(), hit, point) {
            return;
        }
        if hit.slot.can(Capability::Text) {
            self.drag_caret(hit, point);
        } else {
            self.drag_widget(hit.slot, point, self.scale());
        }
    }

    /// Closes outside layers and dropdowns, moves focus, then dispatches to the target.
    fn pointer_pressed(
        &mut self,
        window: &Window,
        hit: Option<Hit<Self::Slot>>,
        shift: bool,
    ) -> Option<PointerEvent<Self::Slot>> {
        self.ui_mut().shift = shift;
        self.dismiss_outside(hit);
        self.dismiss_dropdowns(hit.map(|hit| hit.slot));
        self.focus_on_press(window, hit);
        let hit = hit?;
        self.begin_press(hit);
        if self.press_scroll(self.scroll_hosts(), hit) {
            return None;
        }
        if self
            .widget(hit.slot)
            .is_some_and(|widget| widget.dropdown().is_some())
            && let Some((_, index)) = popup_item(hit.item)
        {
            self.select_dropdown(hit.slot, index);
            return None;
        }
        if hit.slot.can(Capability::Drag) {
            let at = self.ui().pointer;
            self.drag_hit(hit, at);
            None
        } else if hit.item.is_some() && self.has_items(hit.slot) {
            self.press_item(hit)
        } else if hit.slot.can(Capability::Text) {
            self.press_field(window, hit);
            None
        } else {
            self.press_item(hit)
        }
    }

    fn pointer_released(&mut self) -> Vec<PointerEvent<Self::Slot>> {
        let dropped = self.finish_row_drag().map(PointerEvent::Dropped);
        self.release_scrolls(self.scroll_hosts());
        let clicked = match self.end_press() {
            Some((hit, true)) if self.clicked(hit.slot) => Some(PointerEvent::Clicked(hit.slot)),
            _ => None,
        };
        dropped.into_iter().chain(clicked).collect()
    }

    /// If a list action changes the tree, calls `reflow` before revealing the row.
    fn route_key(&mut self, window: &Window, input: &Input, reflow: fn(&mut Self)) -> bool {
        if self.menu_key(input) || self.group_key(self.ui().focus, input) {
            return true;
        }
        let Some(slot) = self.ui().focus else {
            return self.scroll_page_key(input);
        };
        if slot.can(Capability::List)
            && let Some(follow) = self.key_rows(slot, input)
        {
            if follow == Followup::Reflow {
                reflow(self);
            }
            self.reveal_rows(slot, self.scale());
            return true;
        }
        self.widget_key(Some(slot), input)
            || self.edit(window, input)
            || self.scroll_page_key(input)
    }

    fn reset_input(&mut self, window: &Window) -> Vec<PointerEvent<Self::Slot>> {
        self.focus(window, None);
        self.track(None);
        let events = self.pointer_released();
        self.close_layers();
        events
    }

    fn pointer_moved(&mut self, hit: Option<Hit<Self::Slot>>) {
        if let Some(captured) = self.ui().captured() {
            let at = self.ui().pointer;
            self.drag_hit(captured, at);
        }
        self.track(hit);
        self.hover_menus(hit);
        self.advance_row_drag();
    }

    fn wheel(&mut self, dx: f32, dy: f32) {
        let action = ScrollViewAction::Wheel { dx, dy };
        let (hot, focus) = (self.ui().hot, self.ui().focus);
        if hot.is_some()
            && hot == focus
            && hot.is_some_and(|slot| self.text_edit(slot).is_some_and(TextEdit::multiline))
            && self.editing_mut().wheel(action)
        {
            return;
        }
        let hosts = self.scroll_hosts();
        let pointer = self.ui().pointer;
        let around = hosts.iter().find(|host| {
            !host.is_page()
                && self
                    .ui()
                    .hits_within(pointer, host.slot, host.item(ScrollPart::Viewport))
        });
        let target = around
            .map(|host| host.slot)
            .or_else(|| hot.filter(|&slot| hosts.iter().any(|host| host.slot == slot)))
            .or_else(|| self.page_slot());
        if let Some(slot) = target {
            self.send_scroll(slot, action);
        }
    }

    fn area_key(&mut self, slot: Self::Slot, input: &Input) -> bool {
        let dpi = self.ui().dpi;
        let action = self
            .text_input(slot)
            .and_then(|state| self.editing().area.key(state, input, dpi));
        let Some(action) = action else {
            return false;
        };
        self.send_text(slot, action);
        true
    }

    fn fit_edit_scroll(&mut self) -> bool {
        let Some(slot) = self.ui().focus.filter(|slot| slot.can(Capability::Text)) else {
            return false;
        };
        let (Some(widget), Some(nodes)) = (self.ui().node_of(slot, None), self.text_nodes(slot))
        else {
            return false;
        };
        let dpi = self.ui().dpi;
        let mut scroll = std::mem::take(&mut self.editing_mut().scroll);
        let changed = scroll.fit(&self.ui().layout, widget, nodes, dpi);
        self.editing_mut().scroll = scroll;
        changed
    }

    fn scrolled(&self, slot: Self::Slot, mut widget: View) -> View {
        if self.ui().focus != Some(slot) || !slot.can(Capability::Text) {
            return widget;
        }
        if let Some((text_node, _)) = self.text_nodes(slot)
            && let Some(node) = widget.node_mut(text_node)
        {
            node.layout.scroll = self.editing().scroll.scroll.offset;
        }
        widget
    }

    fn update_area(&mut self, slot: Self::Slot, card_w: f32) {
        let width = (card_w - 34.0).max(192.0);
        let Some(text) = self.text_input(slot).map(|input| input.composition().text) else {
            return;
        };
        let style = self.text_style(slot);
        let wrap = (width - 24.0) * self.ui().dpi;
        let mut area = std::mem::take(&mut self.editing_mut().area);
        let (fonts, shaper) = self.chrome_mut().typesetter.parts();
        area.wrap(shaper, fonts, &text, &style, wrap);
        let editing = self.editing_mut();
        editing.area = area;
        editing.area_width = width;
    }

    fn blink(&mut self) {
        if let Some(slot) = self.ui().focus.filter(|slot| slot.can(Capability::Text)) {
            let hidden = !caret_visible(self.chrome_mut().clock.since_input());
            self.send_text(slot, TextInputAction::SetCaretHidden(hidden));
        }
    }

    fn place_ime(&self, window: &Window) {
        let ui = self.ui();
        let Some(slot) = ui.focus.filter(|slot| slot.can(Capability::Ime)) else {
            return;
        };
        let (Some(widget), Some(nodes)) = (ui.node_of(slot, None), self.text_nodes(slot)) else {
            return;
        };
        if let Some(area) = ime_area(&ui.layout, widget, nodes) {
            window.set_ime_cursor_area(area);
        }
    }

    fn edit(&mut self, window: &Window, input: &Input) -> bool {
        let Some(slot) = self.ui().focus else {
            return false;
        };
        let multiline = self.text_edit(slot).is_some_and(TextEdit::multiline);
        let leaves = matches!(
            input,
            Input::Key {
                key: Key::Escape,
                ..
            }
        ) || (!multiline
            && matches!(
                input,
                Input::Key {
                    key: Key::Enter,
                    ..
                }
            ));
        if leaves {
            if !self.composing() {
                self.focus(window, None);
            }
            return true;
        }
        if self.text_edit(slot).is_some() {
            self.edit_text_input(slot, input, multiline);
        }
        matches!(input, Input::Key { .. } | Input::Text(_) | Input::Ime(_))
    }

    fn edit_text_input(&mut self, slot: Self::Slot, input: &Input, multiline: bool) {
        if multiline && self.area_key(slot, input) {
            return;
        }
        let actions = clipboard_command(input).map_or_else(
            || action_for(input, multiline).into_iter().collect(),
            |command| {
                let state = self.text_input(slot).cloned();
                let editing = self.editing_mut();
                if editing.clipboard.is_none() {
                    match SystemClipboard::new() {
                        Ok(clipboard) => editing.clipboard = Some(clipboard),
                        Err(error) => eprintln!("clipboard error: {error}"),
                    }
                }
                match (state, &mut editing.clipboard) {
                    (Some(state), Some(clipboard)) => {
                        match run_command(command, &state, clipboard, multiline) {
                            Ok(actions) => actions,
                            Err(error) => {
                                // A failed Cut returns no delete action, so no text is lost.
                                eprintln!("clipboard error: {error}");
                                Vec::new()
                            }
                        }
                    }
                    _ => Vec::new(),
                }
            },
        );
        for action in actions {
            self.send_text(slot, action);
        }
    }
}
