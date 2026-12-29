//! 同じ種類の部品を可変個持つ 1 つの欄 `Pool`。
//!
//! 欄の項目 (`Hit::item`) が部品の番号になる。部品ごとの欄を宣言せずに、行の数が変わる画面へ
//! 同じ部品を並べるために使う。

use contixion_layout::LayoutRect;

use crate::pointer::{Draggable, Ordinal};
use crate::tokens::Scale;

use super::Dropdown;

use super::Widget;

/// `W` を描くたびに先頭から割り当てる。番号が同じ部品はホバーや遷移の状態を引き継ぐ。
///
/// 描画の手順: `begin`、部品ごとに `next` で状態を受け取り、その `view` の `target` へ
/// `WidgetId::new(slot, Some(番号))` を付ける。押下の解放は `take_clicked` で受ける。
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

    /// 次のフレームの割り当てを先頭へ戻す。
    pub fn begin(&mut self) {
        self.used = 0;
    }

    /// 次の番号の部品。まだ無ければ `make` で作る。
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

    /// 押下中か、直前に押下した部品の番号。
    #[must_use]
    pub const fn held(&self) -> Option<usize> {
        self.held
    }

    /// 候補を確定した部品の番号。
    pub fn take_committed(&mut self) -> Option<usize> {
        self.committed.take()
    }

    /// 全ての部品。
    pub fn iter(&self) -> impl Iterator<Item = &W> {
        self.items.iter()
    }

    /// 全ての部品。時間の進行 (`tick`) を配るために使う。
    pub fn iter_mut(&mut self) -> impl Iterator<Item = &mut W> {
        self.items.iter_mut()
    }

    /// 押下を始めた部品の上で解放したなら、その番号。`PointerEvent::Clicked` を受けて呼ぶ。
    pub fn take_clicked(&mut self) -> Option<usize> {
        self.held.take().filter(|&held| self.hovered == Some(held))
    }
}

impl<W: Widget> Ordinal for Pool<W> {
    /// 押下した部品は `hold` が記録するため、何もしない。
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
        // 解放後も `take_clicked` まで番号を残す。部品の外の項目 (候補の面など) は数えない。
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

    /// 解放が押下した部品の上なら、その部品の切替や通知を行う。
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
