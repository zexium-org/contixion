//! Slot kinds, capabilities and hit target ids.

use crate::item::VIRTUAL_SCROLL;
use crate::widgets::host::Target;
use crate::widgets::{ScrollAxis, ScrollPart};
use std::fmt::Debug;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Capability {
    Ime,
    Text,
    List,
    Virtual,
    Card,
    Drag,
    Layer,
    Keyboard,
    Keys,
    Canvas,
}

pub trait SlotKey: Copy + Eq + Debug + 'static {
    const ALL: &'static [Self];

    fn capabilities(self) -> &'static [Capability];

    #[must_use]
    fn can(self, capability: Capability) -> bool {
        self.capabilities().contains(&capability)
    }
}

/// Encoded in `View::target`: slot ordinal + 1 in the top 8 bits, item ordinal + 1 in the low 24
/// (0 = whole widget). A zero top byte marks a widget-internal part, not a host target.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WidgetId(u32);

impl WidgetId {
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

#[derive(Debug, Clone, Copy)]
pub struct Hit<S> {
    pub slot: S,
    pub item: Option<usize>,
    pub widget: usize,
    pub target: Target,
}

#[must_use]
pub const fn along(axis: ScrollAxis, [x, y]: [f32; 2]) -> f32 {
    match axis {
        ScrollAxis::Horizontal => x,
        ScrollAxis::Vertical => y,
    }
}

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

    #[must_use]
    pub(super) const fn offset(slot: S, base: usize) -> Self {
        Self {
            slot,
            base: Some(base),
        }
    }

    #[must_use]
    pub const fn embedded(slot: S) -> Self {
        Self::offset(slot, 0)
    }

    #[must_use]
    pub const fn window(slot: S) -> Self {
        Self::offset(slot, VIRTUAL_SCROLL)
    }

    #[must_use]
    pub const fn is_page(self) -> bool {
        self.base.is_none()
    }

    #[must_use]
    pub const fn item(self, part: ScrollPart) -> Option<usize> {
        match self.base {
            None => scroll_item(part),
            Some(base) => Some(base + demo_item(part)),
        }
    }

    #[must_use]
    pub fn tag(self, part: ScrollPart) -> u32 {
        WidgetId::new(self.slot, self.item(part)).tag()
    }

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
