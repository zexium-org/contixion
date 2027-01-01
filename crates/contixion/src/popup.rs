//! Open menu and dropdown surfaces: copies and anchor rects, built into `View`s by the screen.

use crate::item::menu_tag;
use crate::tokens::{Scale, Theme};
use crate::widget::SlotKey;
use crate::widgets::view::Measure;
use crate::widgets::{
    ActionMenuState, ContextMenuState, MenuBarState, MenuSite, MenuState, PopoverPlacement, View,
};

const DROPDOWN_OFFSET: f32 = 4.0;

#[derive(Debug, Clone)]
pub enum Popup {
    Context(ContextMenuState),
    Action(Box<ActionMenuState>),
    Bar(MenuBarState),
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
