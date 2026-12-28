//! 開いているメニューの面と候補の面。`Widgets::popups` が開いている面の複製と基準の矩形を控え、画面が測定のたびに `View` へ起こす。

use crate::item::menu_tag;
use crate::tokens::{Scale, Theme};
use crate::widget::SlotKey;
use crate::widgets::view::Measure;
use crate::widgets::{
    ActionMenuState, ContextMenuState, MenuBarState, MenuSite, MenuState, PopoverPlacement, View,
};

/// 候補の面を欄から離す距離 (論理 px)。
const DROPDOWN_OFFSET: f32 = 4.0;

/// 開いている面の複製。
#[derive(Debug, Clone)]
pub enum Popup {
    /// ポインタの位置で開く面。基準の矩形は使わない。
    Context(ContextMenuState),
    /// ボタンの矩形に付く面。
    Action(Box<ActionMenuState>),
    /// 開いている見出しの矩形に付く面。
    Bar(MenuBarState),
    /// 欄の下に開く候補の面。
    Options(MenuState),
}

#[derive(Debug, Clone)]
struct Layer<S> {
    slot: S,
    anchor: Option<[f32; 4]>,
    popup: Popup,
}

impl<S: SlotKey> Layer<S> {
    fn views(
        &self,
        theme: Theme,
        scale: Scale,
        measure: Measure<'_>,
        viewport: [f32; 2],
    ) -> Vec<View> {
        let slot = self.slot;
        let tag = |part| menu_tag(slot, part);
        match (&self.popup, self.anchor) {
            (Popup::Context(menu), _) => menu.overlays(theme, scale, measure, viewport, tag),
            (Popup::Action(menu), Some(anchor)) => {
                menu.overlays(theme, scale, measure, anchor, viewport, tag)
            }
            (Popup::Bar(menu), Some(anchor)) => {
                menu.overlays(theme, scale, measure, anchor, viewport, tag)
            }
            (Popup::Options(menu), Some(anchor)) => {
                let site = MenuSite {
                    anchor,
                    placement: PopoverPlacement::Bottom,
                    offset: DROPDOWN_OFFSET,
                    viewport,
                };
                menu.levels(theme, scale, measure, site, tag)
            }
            _ => Vec::new(),
        }
    }
}

/// 1 フレームの、開いている全ての面。`(種類, 基準の矩形, 複製)` から集める。
#[derive(Debug, Clone)]
pub struct Popups<S> {
    layers: Vec<Layer<S>>,
}

impl<S> FromIterator<(S, Option<[f32; 4]>, Popup)> for Popups<S> {
    fn from_iter<I: IntoIterator<Item = (S, Option<[f32; 4]>, Popup)>>(layers: I) -> Self {
        Self {
            layers: layers
                .into_iter()
                .map(|(slot, anchor, popup)| Layer {
                    slot,
                    anchor,
                    popup,
                })
                .collect(),
        }
    }
}

impl<S: SlotKey> Popups<S> {
    /// 全ての面の `View`。`viewport` は画面の [幅, 高さ] (論理 px)。重ねる順は `SlotKey::ALL` の順。
    #[must_use]
    pub fn views(
        &self,
        theme: Theme,
        scale: Scale,
        measure: Measure<'_>,
        viewport: [f32; 2],
    ) -> Vec<View> {
        self.layers
            .iter()
            .flat_map(|layer| layer.views(theme, scale, measure, viewport))
            .collect()
    }
}
