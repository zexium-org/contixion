//! Layout of the item part (24 bits) of `WidgetId`, read per `Capability`:
//! - normal: child ordinal
//! - popup: `POPUP + level * LEVEL + index`, scroll parts at `POPUP_SCROLL + part`
//! - virtual: row index or id, `DISCLOSURE + id`, `VIRTUAL_SCROLL + part`

use crate::widget::{ScrollHost, SlotKey, WidgetId, scroll_item};
use crate::widgets::{ListViewPart, MenuPart, ScrollPart, TablePart, TreeViewPart};

pub const POPUP: usize = 1000;
const LEVEL: usize = 1000;
const POPUP_SCROLL: usize = 100 * LEVEL;
pub const TAB_CLOSE: usize = 1 << 20;
pub const DISCLOSURE: usize = 1 << 21;
pub const VIRTUAL_SCROLL: usize = 1 << 22;

#[must_use]
pub fn popup_item(item: Option<usize>) -> Option<(usize, usize)> {
    item.and_then(|item| item.checked_sub(POPUP))
        .map(|n| (n / LEVEL, n % LEVEL))
}

#[must_use]
pub fn menu_tag<S: SlotKey>(slot: S, part: MenuPart) -> u32 {
    let item = match part {
        MenuPart::Item { level, index } => POPUP + level * LEVEL + index,
        MenuPart::Scroll(part) => POPUP_SCROLL + scroll_item(part).unwrap_or(0),
    };
    WidgetId::new(slot, Some(item)).tag()
}

pub(crate) const INERT_ITEM: usize = POPUP;

#[must_use]
pub(crate) fn virtual_scroll_tag<S: SlotKey>(slot: S, part: ScrollPart) -> u32 {
    ScrollHost::window(slot).tag(part)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PartSite {
    Item(Option<usize>),
    Scroll(ScrollPart),
}

pub trait Part: Copy {
    fn site(self) -> PartSite;
}

impl Part for ScrollPart {
    fn site(self) -> PartSite {
        PartSite::Scroll(self)
    }
}

impl Part for ListViewPart {
    fn site(self) -> PartSite {
        match self {
            Self::Row(index) => PartSite::Item(Some(index)),
            Self::Scroll(part) => PartSite::Scroll(part),
        }
    }
}

impl Part for TreeViewPart {
    fn site(self) -> PartSite {
        match self {
            Self::Row(id) => PartSite::Item(row_item(id, 0)),
            Self::Disclosure(id) => PartSite::Item(row_item(id, DISCLOSURE)),
            Self::Scroll(part) => PartSite::Scroll(part),
        }
    }
}

impl Part for TablePart {
    fn site(self) -> PartSite {
        match self {
            Self::Row(row) => PartSite::Item(Some(row)),
            Self::Scroll(part) => PartSite::Scroll(part),
        }
    }
}

#[must_use]
pub fn row_item(id: u64, base: usize) -> Option<usize> {
    usize::try_from(id).ok().map(|id| base + id)
}

#[must_use]
pub fn row_of(item: usize) -> Option<u64> {
    if item >= VIRTUAL_SCROLL {
        return None;
    }
    u64::try_from(item.checked_sub(DISCLOSURE).unwrap_or(item)).ok()
}

#[must_use]
pub const fn is_disclosure(item: usize) -> bool {
    item >= DISCLOSURE && item < VIRTUAL_SCROLL
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parts_encode_to_sites() {
        assert_eq!(
            TreeViewPart::Disclosure(7).site(),
            PartSite::Item(Some(DISCLOSURE + 7))
        );
        assert_eq!(TreeViewPart::Row(7).site(), PartSite::Item(Some(7)));
        assert_eq!(TablePart::Row(3).site(), PartSite::Item(Some(3)));
        let part = ScrollPart::Viewport;
        assert_eq!(ListViewPart::Scroll(part).site(), PartSite::Scroll(part));
    }

    #[test]
    fn popup_items_round_trip() {
        assert_eq!(popup_item(Some(POPUP + 2 * LEVEL + 5)), Some((2, 5)));
        assert_eq!(popup_item(Some(3)), None);
        assert_eq!(popup_item(None), None);
    }

    #[test]
    fn rows_split_disclosure_and_scroll() {
        assert_eq!(row_of(7), Some(7));
        assert_eq!(row_of(DISCLOSURE + 7), Some(7));
        assert_eq!(row_of(VIRTUAL_SCROLL + 1), None);
        assert!(is_disclosure(DISCLOSURE + 7));
        assert!(!is_disclosure(7));
        assert_eq!(row_item(7, DISCLOSURE), Some(DISCLOSURE + 7));
    }
}
