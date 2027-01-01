//! Input state held by the host: last frame's hit index, pointer/focus state and menu layers.

use std::collections::HashMap;

use contixion_input::Modifiers;
use contixion_layout::{Layout, LayoutRect, Tree};
use contixion_widgets_core::MotionPreference;

use crate::canvas::CanvasPointer;
use crate::overlay::OverlayHost;
use crate::virtual_list::RowDrag;
use crate::widget::{Capability, Hit, SlotKey, WidgetId};
use crate::widgets::host::{PointerCapture, Target, hit_test};

/// Layer id is the declaration index + 1.
pub struct MenuLayers<S> {
    pub host: OverlayHost,
    slots: Vec<S>,
    keyboard: Option<S>,
    pub armed: bool,
    pub log: String,
    pub(crate) picked: Option<(S, Vec<usize>)>,
}

impl<S: SlotKey> MenuLayers<S> {
    #[must_use]
    pub fn declared() -> Self {
        Self {
            host: OverlayHost::new(),
            slots: S::ALL
                .iter()
                .copied()
                .filter(|slot| slot.can(Capability::Layer))
                .collect(),
            keyboard: S::ALL
                .iter()
                .copied()
                .find(|slot| slot.can(Capability::Keyboard)),
            armed: false,
            log: String::new(),
            picked: None,
        }
    }

    #[must_use]
    pub fn slots(&self) -> &[S] {
        &self.slots
    }

    #[must_use]
    pub const fn keyboard(&self) -> Option<S> {
        self.keyboard
    }

    #[must_use]
    pub fn id_of(&self, slot: S) -> Option<u32> {
        self.slots
            .iter()
            .position(|&candidate| candidate == slot)
            .and_then(|at| u32::try_from(at + 1).ok())
    }

    #[must_use]
    pub fn slot_of(&self, id: u32) -> Option<S> {
        let at = usize::try_from(id.checked_sub(1)?).ok()?;
        self.slots.get(at).copied()
    }

    pub fn reset(&mut self) {
        self.host = OverlayHost::new();
        self.armed = false;
    }
}

pub struct Ui<S> {
    pub tree: Option<Tree>,
    pub layout: Layout,
    pub targets: Vec<Target>,
    nodes: HashMap<u32, usize>,
    pub pointer: [f32; 2],
    pub dpi: f32,
    pub shift: bool,
    pub modifiers: Modifiers,
    band: [f32; 2],
    pub hot: Option<S>,
    pub hot_item: Option<usize>,
    pub pressed: PointerCapture,
    pub focus: Option<S>,
    pub(crate) notified_focus: Option<S>,
    pub(crate) canvas: CanvasPointer<S>,
    pub layers: MenuLayers<S>,
    pub drag: RowDrag,
    pub motion: MotionPreference,
}

impl<S: SlotKey> Ui<S> {
    #[must_use]
    pub fn new(layers: MenuLayers<S>) -> Self {
        Self {
            tree: None,
            layout: Layout {
                rects: Vec::new(),
                clips: Vec::new(),
            },
            targets: Vec::new(),
            nodes: HashMap::new(),
            pointer: [0.0, 0.0],
            dpi: 1.0,
            shift: false,
            modifiers: Modifiers::default(),
            band: [0.0, f32::INFINITY],
            hot: None,
            hot_item: None,
            pressed: PointerCapture::default(),
            focus: None,
            notified_focus: None,
            canvas: CanvasPointer::default(),
            layers,
            drag: RowDrag::default(),
            motion: MotionPreference::from_env(),
        }
    }

    pub fn set_motion_preference(&mut self, preference: MotionPreference) {
        self.motion = preference;
    }

    pub fn install(&mut self, tree: Tree, layout: Layout, targets: Vec<Target>, band: [f32; 2]) {
        self.band = band;
        self.targets = targets
            .into_iter()
            .filter(|target| WidgetId::from_tag(target.tag).is_some())
            .collect();
        self.nodes = self
            .targets
            .iter()
            .map(|target| (target.tag, tree.index(target.node)))
            .collect();
        self.layout = layout;
        self.tree = Some(tree);
    }

    #[must_use]
    pub fn node_of(&self, slot: S, item: Option<usize>) -> Option<usize> {
        self.nodes.get(&WidgetId::new(slot, item).tag()).copied()
    }

    #[must_use]
    pub fn hits_within(&self, point: [f32; 2], slot: S, item: Option<usize>) -> bool {
        let (Some(tree), Some(hit), Some(outer)) =
            (&self.tree, self.hit_at(point), self.node_of(slot, item))
        else {
            return false;
        };
        // Nodes are preorder, so descendants form a contiguous range after `outer`.
        let mut last = outer;
        while let Some(node) = tree.nodes.get(last)
            && node.child_count > 0
        {
            let end = node.child_start as usize + node.child_count as usize - 1;
            let Some(&child) = tree.children.get(end) else {
                break;
            };
            last = child as usize;
        }
        (outer..=last).contains(&tree.index(hit.target.node))
    }

    #[must_use]
    pub fn rect_of(&self, slot: S, item: Option<usize>) -> Option<LayoutRect> {
        self.layout.rects.get(self.node_of(slot, item)?).copied()
    }

    #[must_use]
    pub fn anchor_of(&self, slot: S, item: Option<usize>) -> Option<[f32; 4]> {
        let r = self.rect_of(slot, item)?;
        let k = self.dpi;
        Some([r.x / k, r.y / k, r.width / k, r.height / k])
    }

    #[must_use]
    pub fn pointer_at(&self) -> [f32; 2] {
        self.pointer.map(|axis| axis / self.dpi)
    }

    #[must_use]
    pub fn hit_of(&self, target: Target) -> Option<Hit<S>> {
        let id = WidgetId::from_tag(target.tag)?;
        let slot = id.slot::<S>()?;
        Some(Hit {
            slot,
            item: id.item(),
            // Surfaces opened at a position have no widget rect; use the target's own.
            widget: self
                .node_of(slot, None)
                .or_else(|| self.node_of(slot, id.item()))?,
            target,
        })
    }

    #[must_use]
    pub const fn band(&self) -> [f32; 2] {
        self.band
    }

    #[must_use]
    pub fn in_band(&self, [_, y]: [f32; 2]) -> bool {
        let [top, bottom] = self.band;
        y >= top && y < bottom
    }

    #[must_use]
    pub fn hit_at(&self, point: [f32; 2]) -> Option<Hit<S>> {
        if !self.in_band(point) {
            return None;
        }
        let target = hit_test(self.tree.as_ref()?, &self.layout, &self.targets, point)?;
        self.hit_of(target)
    }

    #[must_use]
    pub fn captured(&self) -> Option<Hit<S>> {
        self.hit_of(self.pressed.resolve(&self.targets, None)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::widgets::view::View;
    use contixion_layout::compute;

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum Probe {
        Plain,
        Menu,
        Bar,
    }

    impl SlotKey for Probe {
        const ALL: &'static [Self] = &[Self::Plain, Self::Menu, Self::Bar];

        fn capabilities(self) -> &'static [Capability] {
            match self {
                Self::Plain => &[],
                Self::Menu => &[Capability::Layer],
                Self::Bar => &[Capability::Layer, Capability::Keyboard],
            }
        }
    }

    #[test]
    fn declared_layers_follow_capabilities_in_order() {
        let layers = MenuLayers::<Probe>::declared();
        assert_eq!(layers.slots(), &[Probe::Menu, Probe::Bar]);
        assert_eq!(layers.keyboard(), Some(Probe::Bar));
        assert_eq!(layers.id_of(Probe::Bar), Some(2));
        assert_eq!(layers.id_of(Probe::Plain), None);
    }

    #[test]
    fn surface_item_hits_without_a_whole_widget_target() {
        let tag = WidgetId::new(Probe::Menu, Some(3)).tag();
        let screen = View::boxed()
            .size(100.0, 100.0)
            .with(View::boxed().size(40.0, 20.0).target(tag));
        let measure = |_: &_| [0.0, 0.0];
        let built = screen.build(&measure).expect("build");
        let layout = compute(&built.tree, [100.0, 100.0]);
        let mut host = Ui::new(MenuLayers::<Probe>::declared());
        host.install(built.tree, layout, built.targets, [0.0, 100.0]);
        let hit = host.hit_at([5.0, 5.0]).expect("hit");
        assert_eq!((hit.slot, hit.item), (Probe::Menu, Some(3)));
    }
}
