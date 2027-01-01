//! `Widgets`: the table from slot to state, with default implementations of shared operations.

use super::*;
use crate::host::Ui;
use crate::item::{INERT_ITEM, Part, PartSite};
use crate::pointer::{Activatable, Draggable, ItemInteractive, MenuSurface, Ordinal};
use crate::popup::Popups;
use crate::text_edit::TextEdit;
use crate::tokens::{Scale, Theme};
use crate::virtual_list::Followup;
use crate::widgets::View;
use crate::widgets::view::Built;
use crate::widgets::{ActionGroupState, Interactive, Modifiers, ScrollPart, ScrollViewAction};
use contixion_input::{Input, TextInputAction, TextInputState};
use contixion_layout::Layout;
use std::path::PathBuf;

pub trait Widgets {
    type Slot: SlotKey;

    fn widget(&self, slot: Self::Slot) -> Option<&dyn Widget>;

    fn widget_mut(&mut self, slot: Self::Slot) -> Option<&mut dyn Widget>;

    fn ui(&self) -> &Ui<Self::Slot>;

    fn ui_mut(&mut self) -> &mut Ui<Self::Slot>;

    fn scroll_hosts(&self) -> &'static [ScrollHost<Self::Slot>] {
        &[]
    }

    fn menu_mut(&mut self, _slot: Self::Slot) -> Option<&mut dyn MenuSurface> {
        None
    }

    fn interactive_mut(&mut self, slot: Self::Slot) -> Option<&mut dyn Interactive> {
        self.widget_mut(slot)?.interactive()
    }

    fn activatable_mut(&mut self, slot: Self::Slot) -> Option<&mut dyn Activatable> {
        self.widget_mut(slot)?.activatable()
    }

    fn draggable_mut(&mut self, slot: Self::Slot) -> Option<&mut dyn Draggable> {
        self.widget_mut(slot)?.draggable()
    }

    fn ordinal_mut(&mut self, slot: Self::Slot) -> Option<&mut dyn Ordinal> {
        self.widget_mut(slot)?.ordinal()
    }

    fn item_mut(&mut self, slot: Self::Slot) -> Option<&mut dyn ItemInteractive> {
        self.widget_mut(slot)?.item_interactive()
    }

    fn surface_mut(&mut self, slot: Self::Slot) -> Option<&mut dyn MenuSurface> {
        if self.menu_mut(slot).is_some() {
            return self.menu_mut(slot);
        }
        self.widget_mut(slot)?.menu_surface()
    }

    fn target_widget(&self, slot: Self::Slot, widget: View) -> View {
        super::ops_target::target_widget(self, slot, widget)
    }

    fn target_card(&self, slot: Self::Slot, card: View, widget: View) -> (View, View) {
        super::ops_target::target_card(self, slot, card, widget)
    }

    fn popups(&mut self) -> Popups<Self::Slot> {
        super::ops_target::popups(self)
    }

    fn text_edit(&self, slot: Self::Slot) -> Option<&dyn TextEdit> {
        self.widget(slot)?.text_edit()
    }

    fn text_edit_mut(&mut self, slot: Self::Slot) -> Option<&mut dyn TextEdit> {
        self.widget_mut(slot)?.text_edit_mut()
    }

    fn group(&self, slot: Self::Slot) -> Option<&ActionGroupState> {
        self.widget(slot)?.group()
    }

    fn group_mut(&mut self, slot: Self::Slot) -> Option<&mut ActionGroupState> {
        self.widget_mut(slot)?.group_mut()
    }

    fn text_input(&self, slot: Self::Slot) -> Option<&TextInputState> {
        self.text_edit(slot).map(TextEdit::input)
    }

    fn send_text(&mut self, slot: Self::Slot, action: TextInputAction) {
        if let Some(edit) = self.text_edit_mut(slot) {
            edit.dispatch(action);
        }
    }

    fn activate_widget(&mut self, slot: Self::Slot) -> bool {
        self.activatable_mut(slot)
            .map(Activatable::activate)
            .is_some()
    }

    fn drag_widget(&mut self, slot: Self::Slot, point: [f32; 2], scale: crate::tokens::Scale) {
        super::ops_target::drag_widget(self, slot, point, scale)
    }

    fn press_item(&mut self, hit: Hit<Self::Slot>) -> Option<PointerEvent<Self::Slot>> {
        super::ops_target::press_item(self, hit)
    }

    fn has_items(&mut self, slot: Self::Slot) -> bool {
        self.ordinal_mut(slot).is_some() || self.group_mut(slot).is_some()
    }

    fn select_ordinal(&mut self, slot: Self::Slot, ordinal: usize) -> bool {
        self.ordinal_mut(slot)
            .map(|widget| widget.select_ordinal(ordinal))
            .is_some()
    }

    fn press_side(&mut self, slot: Self::Slot, upper: bool) -> bool {
        self.widget_mut(slot)
            .and_then(Widget::side_press)
            .is_some_and(|widget| widget.press_side(upper))
    }

    fn dropdown_open(&self, slot: Self::Slot) -> bool {
        self.widget(slot)
            .and_then(Widget::dropdown)
            .is_some_and(Dropdown::is_open)
    }

    fn toggle_dropdown(&mut self, slot: Self::Slot) {
        if let Some(dropdown) = self.widget_mut(slot).and_then(Widget::dropdown_mut) {
            dropdown.toggle();
        }
        let open = self.dropdown_open(slot);
        if let Some(surface) = self.surface_mut(slot) {
            surface.set_open(open);
        }
    }

    /// Called by the shell every frame.
    fn tick_surfaces(&mut self, dt: std::time::Duration) -> bool {
        let mut running = false;
        for &slot in <Self::Slot as SlotKey>::ALL {
            if let Some(surface) = self.surface_mut(slot) {
                running |= surface.tick(dt);
            }
        }
        running
    }

    fn surfaces_animating(&mut self) -> bool {
        <Self::Slot as SlotKey>::ALL
            .iter()
            .any(|&slot| self.surface_mut(slot).is_some_and(|s| s.animating()))
    }

    /// Called by the shell every frame. Menu scrolls are advanced by `tick_surfaces`.
    fn tick_scrolls(&mut self, dt: std::time::Duration) -> bool {
        let preference = self.ui().motion;
        let mut running = false;
        for &slot in <Self::Slot as SlotKey>::ALL {
            if let Some(scroll) = self.widget_mut(slot).and_then(Widget::scrollable) {
                running |= scroll.tick_scroll(dt, preference);
            }
        }
        running
    }

    fn scrolls_animating(&mut self) -> bool {
        <Self::Slot as SlotKey>::ALL.iter().any(|&slot| {
            self.widget_mut(slot)
                .and_then(Widget::scrollable)
                .is_some_and(|s| s.scroll_animating())
        })
    }

    fn select_dropdown(&mut self, slot: Self::Slot, index: usize) {
        super::ops_target::select_dropdown(self, slot, index)
    }

    fn dismiss_dropdowns(&mut self, inside: Option<Self::Slot>) {
        super::ops_target::dismiss_dropdowns(self, inside)
    }

    fn hover_all(&mut self, hot: Option<Self::Slot>) {
        super::ops_focus::hover_all(self, hot)
    }

    fn hover_items(&mut self, hot: Option<Self::Slot>, item: Option<usize>) {
        super::ops_focus::hover_items(self, hot, item)
    }

    fn hold_widget(&mut self, slot: Self::Slot, item: Option<usize>, on: bool) {
        if let Some(widget) = self.widget_mut(slot) {
            widget.hold(item, on);
        }
    }

    fn track(&mut self, hit: Option<Hit<Self::Slot>>) {
        super::ops_focus::track(self, hit)
    }

    fn begin_press(&mut self, hit: Hit<Self::Slot>) {
        self.ui_mut().pressed.begin(hit.target);
        self.hold_widget(hit.slot, hit.item, true);
    }

    fn end_press(&mut self) -> Option<(Hit<Self::Slot>, bool)> {
        let hit = self.ui().captured();
        let _ = self.ui_mut().pressed.end();
        let hit = hit?;
        self.hold_widget(hit.slot, hit.item, false);
        let inside = self.ui().hot == Some(hit.slot);
        Some((hit, inside))
    }

    fn clicked(&mut self, slot: Self::Slot) -> bool {
        self.widget_mut(slot).is_some_and(Widget::clicked)
    }

    fn set_focus(&mut self, next: Option<Self::Slot>) -> bool {
        super::ops_focus::set_focus(self, next)
    }

    fn focus_widget(&mut self, slot: Self::Slot, on: bool) {
        super::ops_focus::focus_widget(self, slot, on)
    }

    fn press_focus_target(&self, hit: Option<Hit<Self::Slot>>) -> Option<Option<Self::Slot>> {
        super::ops_focus::press_focus_target(self, hit)
    }

    fn takes_focus(&self, slot: Self::Slot) -> bool {
        slot.can(Capability::Text) || self.holds_focus(slot)
    }

    fn holds_focus(&self, slot: Self::Slot) -> bool {
        slot.can(Capability::List) || slot.can(Capability::Keys) || self.group(slot).is_some()
    }

    fn widget_key(&mut self, focus: Option<Self::Slot>, input: &Input) -> bool {
        focus
            .and_then(|slot| self.widget_mut(slot))
            .is_some_and(|widget| widget.key(input))
    }

    fn page_slot(&self) -> Option<Self::Slot> {
        self.scroll_hosts()
            .iter()
            .find(|host| host.is_page())
            .map(|host| host.slot)
    }

    fn scroll_page(&mut self, action: ScrollViewAction) {
        if let Some(page) = self
            .page_slot()
            .and_then(|slot| self.widget_mut(slot))
            .and_then(|widget| widget.scrollable())
        {
            page.scroll(action);
        }
    }

    fn scroll_page_to_top(&mut self) {
        self.scroll_page(ScrollViewAction::ScrollTo([0.0, 0.0]));
    }

    fn scroll_tag(&self, slot: Self::Slot, part: ScrollPart) -> u32 {
        self.scroll_hosts()
            .iter()
            .find(|host| host.slot == slot)
            .map_or_else(
                || WidgetId::new(slot, Some(INERT_ITEM)).tag(),
                |host| host.tag(part),
            )
    }

    fn part_tag<P: Part>(&self, slot: Self::Slot, part: P) -> u32 {
        match part.site() {
            PartSite::Item(item) => WidgetId::new(slot, item).tag(),
            PartSite::Scroll(part) => self.scroll_tag(slot, part),
        }
    }

    fn item_tag(slot: Self::Slot, index: usize) -> u32 {
        WidgetId::new(slot, Some(index)).tag()
    }

    fn page_body(&mut self, theme: Theme, scale: Scale, window: [f32; 2], content: View) -> View {
        super::ops_scroll::page_body(self, theme, scale, window, content)
    }

    fn measure_scrolls(&mut self, built: &Built, layout: &Layout) -> bool {
        super::ops_scroll::measure_scrolls(self, built, layout)
    }

    fn scroll_page_key(&mut self, input: &Input) -> bool {
        super::ops_scroll::scroll_page_key(self, input)
    }

    fn send_scroll(&mut self, slot: Self::Slot, action: ScrollViewAction) {
        if let Some(scroll) = self.widget_mut(slot).and_then(Widget::scrollable) {
            scroll.scroll(action);
        }
    }

    fn press_scroll(&mut self, hosts: &[ScrollHost<Self::Slot>], hit: Hit<Self::Slot>) -> bool {
        super::ops_scroll::press_scroll(self, hosts, hit)
    }

    fn drag_scroll(
        &mut self,
        hosts: &[ScrollHost<Self::Slot>],
        hit: Hit<Self::Slot>,
        pointer: [f32; 2],
    ) -> bool {
        super::ops_scroll::drag_scroll(self, hosts, hit, pointer)
    }

    fn release_scrolls(&mut self, hosts: &[ScrollHost<Self::Slot>]) {
        super::ops_scroll::release_scrolls(self, hosts)
    }

    fn shift_modifiers(&self) -> Modifiers {
        Modifiers {
            shift: self.ui().shift,
            ..Modifiers::default()
        }
    }

    fn click_row(&mut self, hit: Hit<Self::Slot>) -> Followup {
        super::ops_rows::click_row(self, hit)
    }

    fn key_rows(&mut self, slot: Self::Slot, input: &Input) -> Option<Followup> {
        super::ops_rows::key_rows(self, slot, input)
    }

    fn reveal_rows(&mut self, slot: Self::Slot, scale: crate::tokens::Scale) {
        super::ops_rows::reveal_rows(self, slot, scale)
    }

    fn edge_scroll_rows(&mut self, slot: Self::Slot, seconds: f32, max_speed: f32) {
        super::ops_rows::edge_scroll_rows(self, slot, seconds, max_speed)
    }

    fn tick_row_drag(&mut self, seconds: f32, max_speed: f32) {
        super::ops_rows::tick_row_drag(self, seconds, max_speed)
    }

    fn file_hover(&mut self, on: bool) {
        super::ops_rows::file_hover(self, on)
    }

    fn file_drop<'a>(&mut self, paths: &'a [PathBuf]) -> &'a [PathBuf] {
        super::ops_rows::file_drop(self, paths)
    }

    fn begin_row_drag(&mut self, hit: Hit<Self::Slot>, kind: u32) {
        super::ops_rows::begin_row_drag(self, hit, kind)
    }

    fn advance_row_drag(&mut self) {
        super::ops_rows::advance_row_drag(self)
    }

    fn finish_row_drag(&mut self) -> Option<DragEnd<Self::Slot>> {
        super::ops_rows::finish_row_drag(self)
    }

    fn sync_layers(&mut self) {
        super::ops_layers::sync_layers(self)
    }

    fn layer_of(&mut self, hit: Hit<Self::Slot>) -> Option<u32> {
        super::ops_layers::layer_of(self, hit)
    }

    fn close_surface(&mut self, slot: Self::Slot) {
        super::ops_layers::close_surface(self, slot)
    }

    fn dismiss_outside(&mut self, hit: Option<Hit<Self::Slot>>) {
        super::ops_layers::dismiss_outside(self, hit)
    }

    fn after_menu(&mut self) {
        super::ops_layers::after_menu(self)
    }

    fn menu_key(&mut self, input: &Input) -> bool {
        super::ops_layers::menu_key(self, input)
    }

    fn hover_menus(&mut self, hit: Option<Hit<Self::Slot>>) {
        super::ops_layers::hover_menus(self, hit)
    }

    fn activate_menu(&mut self, hit: Hit<Self::Slot>) {
        super::ops_layers::activate_menu(self, hit)
    }

    fn press_secondary(&mut self, hit: Option<Hit<Self::Slot>>) {
        super::ops_layers::press_secondary(self, hit)
    }

    fn open_surface(&mut self, slot: Self::Slot, at: [f32; 2]) {
        super::ops_layers::open_surface(self, slot, at)
    }

    fn close_layers(&mut self) {
        super::ops_layers::close_layers(self)
    }

    fn arm_keyboard(&mut self) {
        super::ops_layers::arm_keyboard(self)
    }

    fn group_key(&mut self, focus: Option<Self::Slot>, input: &Input) -> bool {
        super::ops_layers::group_key(self, focus, input)
    }
}
