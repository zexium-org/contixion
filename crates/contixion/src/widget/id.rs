//! スロットの種類・性質とヒット対象の識別子。

use crate::item::VIRTUAL_SCROLL;
use crate::widgets::host::Target;
use crate::widgets::{ScrollAxis, ScrollPart};
use std::fmt::Debug;

/// スロットの性質。

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Capability {
    /// IME を有効にする文字入力欄。
    Ime,
    /// 文字入力欄。
    Text,
    /// キー操作のためフォーカスを持つ仮想化リスト。
    List,
    /// 仮想化された行を持つウィジェット。
    Virtual,
    /// 閉じた状態で寸法を持たないため、カード全体を操作対象にする。
    Card,
    /// 押下から解放まで、ポインタ位置で値を決める。
    Drag,
    /// メニューの層を持つ面。宣言順が層の順になる。
    Layer,
    /// 閉じていてもキー操作で受けられる面。`Layer` と併せて宣言する。
    Keyboard,
    /// 文字入力ではないが、フォーカスを持ってキー操作を受ける。
    Keys,
    /// ポインタの操作をそのまま `Shell::canvas` へ渡す描画面。
    Canvas,
}

/// ホストが並べる部品の種類。宣言順の全種類と性質を持つ。
pub trait SlotKey: Copy + Eq + Debug + 'static {
    /// 宣言順の全種類。`WidgetId` の上位 8 bit はこの添字 + 1。
    const ALL: &'static [Self];

    fn capabilities(self) -> &'static [Capability];

    #[must_use]
    fn can(self, capability: Capability) -> bool {
        self.capabilities().contains(&capability)
    }
}

/// ヒット対象の識別子。`View::target` の `tag` に符号化される。
/// 種類の序数 + 1 を上位 8 bit、項目の序数 + 1 を下位 24 bit に持ち、項目部 0 はウィジェット全体を指す。
/// 上位 8 bit が 0 の `tag` はウィジェット内部の部位であり、ホストの対象ではない。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WidgetId(u32);

impl WidgetId {
    /// 項目部の最大値 (24 bit)。
    pub const ITEM_MAX: u32 = 0x00FF_FFFF;

    #[must_use]
    pub fn new<S: SlotKey>(slot: S, item: Option<usize>) -> Self {
        let ordinal = S::ALL
            .iter()
            .position(|&candidate| candidate == slot)
            .map_or(0, |at| u32::try_from(at + 1).unwrap_or(0));
        let item = item.map_or(0, |i| {
            u32::try_from(i + 1).map_or(Self::ITEM_MAX, |n| n.min(Self::ITEM_MAX))
        });
        Self((ordinal << 24) | item)
    }

    /// `tag` がホストの対象なら、その識別子。
    #[must_use]
    pub const fn from_tag(tag: u32) -> Option<Self> {
        if tag >> 24 == 0 {
            None
        } else {
            Some(Self(tag))
        }
    }

    #[must_use]
    pub const fn tag(self) -> u32 {
        self.0
    }

    #[must_use]
    pub fn slot<S: SlotKey>(self) -> Option<S> {
        let ordinal = usize::try_from((self.0 >> 24).checked_sub(1)?).ok()?;
        S::ALL.get(ordinal).copied()
    }

    #[must_use]
    pub fn item(self) -> Option<usize> {
        (self.0 & Self::ITEM_MAX)
            .checked_sub(1)
            .and_then(|n| usize::try_from(n).ok())
    }
}

/// 直前のフレームのヒット判定の結果。`widget` はウィジェットの根の `Tree` 添字。
#[derive(Debug, Clone, Copy)]
pub struct Hit<S> {
    pub slot: S,
    pub item: Option<usize>,
    pub widget: usize,
    pub target: Target,
}

/// `[x, y]` の `axis` 方向の成分。
#[must_use]
pub const fn along(axis: ScrollAxis, [x, y]: [f32; 2]) -> f32 {
    match axis {
        ScrollAxis::Horizontal => x,
        ScrollAxis::Vertical => y,
    }
}

/// 窓を `None`、内容を 0 から数える `ScrollView` の部位の項目。
#[must_use]
pub const fn scroll_item(part: ScrollPart) -> Option<usize> {
    match part {
        ScrollPart::Viewport => None,
        ScrollPart::Content => Some(0),
        ScrollPart::Track(ScrollAxis::Vertical) => Some(1),
        ScrollPart::Thumb(ScrollAxis::Vertical) => Some(2),
        ScrollPart::Track(ScrollAxis::Horizontal) => Some(3),
        ScrollPart::Thumb(ScrollAxis::Horizontal) => Some(4),
    }
}

/// 窓も 0 から数える `ScrollView` の部位の項目。
#[must_use]
const fn demo_item(part: ScrollPart) -> usize {
    match part {
        ScrollPart::Viewport => 0,
        ScrollPart::Content => 1,
        ScrollPart::Track(ScrollAxis::Vertical) => 2,
        ScrollPart::Thumb(ScrollAxis::Vertical) => 3,
        ScrollPart::Track(ScrollAxis::Horizontal) => 4,
        ScrollPart::Thumb(ScrollAxis::Horizontal) => 5,
    }
}

const SCROLL_PARTS: [ScrollPart; 6] = [
    ScrollPart::Viewport,
    ScrollPart::Content,
    ScrollPart::Track(ScrollAxis::Vertical),
    ScrollPart::Thumb(ScrollAxis::Vertical),
    ScrollPart::Track(ScrollAxis::Horizontal),
    ScrollPart::Thumb(ScrollAxis::Horizontal),
];

/// つまみとトラックを持つ `ScrollViewState` の持ち主。`base` が `None` なら `scroll_item`、
/// `Some(base)` なら `base + demo_item` を項目にする。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScrollHost<S> {
    pub slot: S,
    base: Option<usize>,
}

impl<S: SlotKey> ScrollHost<S> {
    #[must_use]
    pub const fn page(slot: S) -> Self {
        Self { slot, base: None }
    }

    /// 項目を `base + demo_item` で数える持ち主。
    #[must_use]
    pub(super) const fn offset(slot: S, base: usize) -> Self {
        Self {
            slot,
            base: Some(base),
        }
    }

    /// 部品の中に埋め込んだ `ScrollView` の持ち主。
    #[must_use]
    pub const fn embedded(slot: S) -> Self {
        Self::offset(slot, 0)
    }

    /// 仮想化リストの窓の持ち主。
    #[must_use]
    pub const fn window(slot: S) -> Self {
        Self::offset(slot, VIRTUAL_SCROLL)
    }

    /// ページ全体のスクロール部品か。
    #[must_use]
    pub const fn is_page(self) -> bool {
        self.base.is_none()
    }

    /// `part` の `WidgetId` の項目。
    #[must_use]
    pub const fn item(self, part: ScrollPart) -> Option<usize> {
        match self.base {
            None => scroll_item(part),
            Some(base) => Some(base + demo_item(part)),
        }
    }

    /// `part` の `tag`。
    #[must_use]
    pub fn tag(self, part: ScrollPart) -> u32 {
        WidgetId::new(self.slot, self.item(part)).tag()
    }

    /// `hosts` のうち、`slot` の `item` が指す持ち主と部位。
    #[must_use]
    pub fn of(hosts: &[Self], slot: S, item: Option<usize>) -> Option<(Self, ScrollPart)> {
        hosts
            .iter()
            .filter(|host| host.slot == slot)
            .find_map(|&host| {
                SCROLL_PARTS
                    .into_iter()
                    .find(|&part| host.item(part) == item)
                    .map(|part| (host, part))
            })
    }
}
