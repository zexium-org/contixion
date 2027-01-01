//! `Pool`: one slot holding a variable number of same-kind widgets, addressed by `Hit::item`.

use contixion_layout::LayoutRect;

use crate::pointer::{Draggable, Ordinal};
use crate::tokens::Scale;

use super::Dropdown;

use super::Widget;

/// Allocates from the start each frame, so the same index keeps hover and transitions.
/// Call `begin`, then `next` per widget, tag its view with `WidgetId::new(slot, Some(index))`,
/// and read releases with `take_clicked`.
#[derive(Debug)]
pub struct Pool<W> {
    items: Vec<W>,
    used: usize,
    hovered: Option<usize>,
    held: Option<usize>,
    committed: Option<usize>,
}

impl<W> Default for Pool<W> {
    fn default() -> Self {
        Self {
            items: Vec::new(),
            used: 0,
            hovered: None,
            held: None,
            committed: None,
        }
    }
}

impl<W: Widget> Pool<W> {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn begin(&mut self) {
        self.used = 0;
    }

    pub fn next_with(&mut self, make: impl FnOnce() -> W) -> (usize, &mut W) {
        let index = self.used;
        self.used += 1;
        if index == self.items.len() {
            self.items.push(make());
        }
        (index, &mut self.items[index])
    }

    #[must_use]
    pub fn get(&self, index: usize) -> Option<&W> {
        self.items.get(index)
    }

    pub fn get_mut(&mut self, index: usize) -> Option<&mut W> {
        self.items.get_mut(index)
    }

    #[must_use]
    pub const fn held(&self) -> Option<usize> {
        self.held
    }

    pub fn take_committed(&mut self) -> Option<usize> {
        self.committed.take()
    }

    pub fn iter(&self) -> impl Iterator<Item = &W> {
        self.items.iter()
    }

    pub fn iter_mut(&mut self) -> impl Iterator<Item = &mut W> {
        self.items.iter_mut()
    }

    pub fn take_clicked(&mut self) -> Option<usize> {
        self.held.take().filter(|&held| self.hovered == Some(held))
    }
}

impl<W: Widget> Ordinal for Pool<W> {
    fn select_ordinal(&mut self, _ordinal: usize) {}
}

impl<W: Widget> Draggable for Pool<W> {
    fn area_item(&self) -> Option<usize> {
        self.held
    }

    fn drag_to(&mut self, area: LayoutRect, point: [f32; 2], scale: Scale) {
        if let Some(widget) = self.held.and_then(|held| self.items.get_mut(held))
            && let Some(draggable) = widget.draggable()
        {
            draggable.drag_to(area, point, scale);
        }
    }
}

impl<W: Widget> Dropdown for Pool<W> {
    fn is_open(&self) -> bool {
        self.held
            .and_then(|held| self.items.get(held)?.dropdown())
            .is_some_and(Dropdown::is_open)
    }

    fn toggle(&mut self) {
        if let Some(widget) = self.held.and_then(|held| self.items.get_mut(held))
            && let Some(dropdown) = widget.dropdown_mut()
        {
            dropdown.toggle();
        }
    }

    fn commit(&mut self, label: String) {
        if let Some(widget) = self.held.and_then(|held| self.items.get_mut(held))
            && let Some(dropdown) = widget.dropdown_mut()
        {
            dropdown.commit(label);
            self.committed = self.held;
        }
    }

    fn anchor_item(&self) -> Option<usize> {
        self.held
    }
}

impl<W: Widget> Widget for Pool<W> {
    fn dropdown(&self) -> Option<&dyn Dropdown> {
        self.held
            .and_then(|held| self.items.get(held)?.dropdown())?;
        Some(self)
    }

    fn dropdown_mut(&mut self) -> Option<&mut dyn Dropdown> {
        Widget::dropdown(self)?;
        Some(self)
    }

    fn draggable(&mut self) -> Option<&mut dyn Draggable> {
        let held = self.held?;
        self.items.get_mut(held)?.draggable()?;
        Some(self)
    }

    fn ordinal(&mut self) -> Option<&mut dyn Ordinal> {
        Some(self)
    }

    fn hover(&mut self, on: bool) {
        if !on {
            self.hover_item(None);
        }
    }

    fn hover_item(&mut self, item: Option<usize>) {
        self.hovered = item;
        for (index, widget) in self.items.iter_mut().enumerate() {
            widget.hover(item == Some(index));
        }
    }

    fn hold(&mut self, item: Option<usize>, on: bool) {
        // Keep the index until `take_clicked`; items outside a widget (e.g. dropdown) do not count.
        let item = item.filter(|&item| item < self.items.len());
        if on && item.is_some() {
            if item != self.held && self.is_open() {
                self.toggle();
            }
            self.held = item;
        }
        if let Some(widget) = self.held.and_then(|held| self.items.get_mut(held)) {
            widget.hold(None, on);
        }
    }

    fn clicked(&mut self) -> bool {
        let Some(held) = self.held.filter(|&held| self.hovered == Some(held)) else {
            return false;
        };
        let Some(widget) = self.items.get_mut(held) else {
            return false;
        };
        if let Some(activatable) = widget.activatable() {
            activatable.activate();
        } else {
            widget.clicked();
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::widgets::{ButtonState, CheckboxState};

    #[test]
    fn release_on_the_pressed_item_clicks_it() {
        let mut pool = Pool::new();
        for label in ["a", "b"] {
            pool.next_with(|| ButtonState::new(label));
        }
        pool.hover_item(Some(1));
        pool.hold(Some(1), true);
        pool.hold(Some(1), false);
        assert!(pool.clicked());
        assert_eq!(pool.take_clicked(), Some(1));
        assert_eq!(pool.take_clicked(), None);
    }

    #[test]
    fn release_elsewhere_does_nothing() {
        let mut pool = Pool::new();
        pool.next_with(|| CheckboxState::new("a"));
        pool.hover_item(Some(0));
        pool.hold(Some(0), true);
        pool.hover_item(None);
        pool.hold(Some(0), false);
        assert!(!pool.clicked());
        assert!(!pool.get(0).is_some_and(|checkbox| checkbox.is_selected));
    }

    #[test]
    fn indices_restart_each_frame() {
        let mut pool = Pool::new();
        assert_eq!(pool.next_with(|| ButtonState::new("a")).0, 0);
        pool.begin();
        assert_eq!(pool.next_with(|| ButtonState::new("b")).1.label, "a");
    }
}
