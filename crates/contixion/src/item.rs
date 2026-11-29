//! `WidgetId` の項目部 (24 bit) の区分。種類の性質 (`Capability`) ごとに、同じ数値を別の意味で読む。
//!
//! - 通常: 子の序数。
//! - `Popup` (メニューの面を持つ種類): 項目は `POPUP + 階層 × 100 + 添字`、面のスクロール部品は `POPUP × 10 + 部位`。
//! - `Virtual` (仮想化リスト): 行は添字または id、開閉記号は `DISCLOSURE + id`、
//!   窓のスクロール部品は `VIRTUAL_SCROLL + 部位`。

use crate::widget::{SlotKey, WidgetId, demo_item, scroll_item};
use crate::widgets::{MenuPart, ScrollPart};

/// メニューの面の項目の区分の始点。
pub const POPUP: usize = 1000;
/// 仮想化リストの開閉記号の区分の始点。
pub const DISCLOSURE: usize = 1 << 21;
/// 仮想化リストのスクロール部品の区分の始点。
pub const VIRTUAL_SCROLL: usize = 1 << 22;

/// メニューの面の `item` が指す [階層, 添字]。面の項目でなければ `None`。
#[must_use]
pub fn popup_item(item: Option<usize>) -> Option<(usize, usize)> {
    item.and_then(|item| item.checked_sub(POPUP))
        .map(|n| (n / 100, n % 100))
}

/// メニューの面の部位の `tag`。
#[must_use]
pub fn menu_tag<S: SlotKey>(slot: S, part: MenuPart) -> u32 {
    let item = match part {
        MenuPart::Item { level, index } => POPUP + level * 100 + index,
        MenuPart::Scroll(part) => POPUP * 10 + scroll_item(part).unwrap_or(0),
    };
    WidgetId::new(slot, Some(item)).tag()
}

/// 仮想化リストの窓のスクロール部品の `tag`。
#[must_use]
pub fn virtual_scroll_tag<S: SlotKey>(slot: S, part: ScrollPart) -> u32 {
    WidgetId::new(slot, Some(VIRTUAL_SCROLL + demo_item(part))).tag()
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
    fn popup_items_round_trip() {
        assert_eq!(popup_item(Some(POPUP + 205)), Some((2, 5)));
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
