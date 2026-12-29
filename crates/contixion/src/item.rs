//! `WidgetId` の項目部 (24 bit) の区分。種類の性質 (`Capability`) ごとに、同じ数値を別の意味で読む。
//!
//! - 通常: 子の序数。
//! - `Popup` (メニューの面を持つ種類): 項目は `POPUP + 階層 × LEVEL + 添字`、面のスクロール部品は `POPUP_SCROLL + 部位`。
//! - `Virtual` (仮想化リスト): 行は添字または id、開閉記号は `DISCLOSURE + id`、
//!   窓のスクロール部品は `VIRTUAL_SCROLL + 部位`。
//!
//! ウィジェットの部位 (`Part`) から `tag` への符号化は `Widgets::part_tag` が行う。

use crate::widget::{ScrollHost, SlotKey, WidgetId, scroll_item};
use crate::widgets::{ListViewPart, MenuPart, ScrollPart, TablePart, TreeViewPart};

/// メニューの面の項目の区分の始点。
pub const POPUP: usize = 1000;
/// メニューの 1 階層に割り当てる項目の数。
const LEVEL: usize = 1000;
/// メニューの面のスクロール部品の区分の始点。
const POPUP_SCROLL: usize = 100 * LEVEL;
/// タブの閉じる印の区分の始点。項目は `TAB_CLOSE + タブの番号`。
pub const TAB_CLOSE: usize = 1 << 20;
/// 仮想化リストの開閉記号の区分の始点。
pub const DISCLOSURE: usize = 1 << 21;
/// 仮想化リストのスクロール部品の区分の始点。
pub const VIRTUAL_SCROLL: usize = 1 << 22;

/// メニューの面の `item` が指す [階層, 添字]。面の項目でなければ `None`。
#[must_use]
pub fn popup_item(item: Option<usize>) -> Option<(usize, usize)> {
    item.and_then(|item| item.checked_sub(POPUP))
        .map(|n| (n / LEVEL, n % LEVEL))
}

/// メニューの面の部位の `tag`。
#[must_use]
pub fn menu_tag<S: SlotKey>(slot: S, part: MenuPart) -> u32 {
    let item = match part {
        MenuPart::Item { level, index } => POPUP + level * LEVEL + index,
        MenuPart::Scroll(part) => POPUP_SCROLL + scroll_item(part).unwrap_or(0),
    };
    WidgetId::new(slot, Some(item)).tag()
}

/// 選べない項目。スクロール部品の持ち主でない種類の、スクロール部位に付ける。
pub(crate) const INERT_ITEM: usize = POPUP;

/// 仮想化リストの窓のスクロール部品の `tag`。
#[must_use]
pub(crate) fn virtual_scroll_tag<S: SlotKey>(slot: S, part: ScrollPart) -> u32 {
    ScrollHost::window(slot).tag(part)
}

/// ウィジェットの部位の置き場所。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PartSite {
    /// `WidgetId` の項目。`None` はウィジェット全体。
    Item(Option<usize>),
    /// スクロール部品の部位。
    Scroll(ScrollPart),
}

/// `view_with` が `View::target` に付ける部位。`tag` への符号化はホストが `Widgets::part_tag` で行う。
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

/// 仮想化リストの行 `id` の項目。`base` は行なら 0、開閉記号なら `DISCLOSURE`。
#[must_use]
pub fn row_item(id: u64, base: usize) -> Option<usize> {
    usize::try_from(id).ok().map(|id| base + id)
}

/// 仮想化リストの項目が属する行の id。スクロール部品は `None`。
#[must_use]
pub fn row_of(item: usize) -> Option<u64> {
    if item >= VIRTUAL_SCROLL {
        return None;
    }
    u64::try_from(item.checked_sub(DISCLOSURE).unwrap_or(item)).ok()
}

/// 仮想化リストの項目が、開閉記号なら `true`。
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
