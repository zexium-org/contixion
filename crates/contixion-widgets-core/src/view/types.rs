use accesskit::{HasPopup, Node as AccessNode, NodeId as AccessNodeId, Role};
use contixion_icons::{IconData, IconName, data};
use contixion_layout::{AUTO, LayoutNode, NodeId, Paint, Tree};

use crate::host::Target;

pub const CLEAR: [f32; 4] = [0.0; 4];

pub const PREVIEW: [f32; 2] = [240.0, 140.0];

#[derive(Debug, Clone, PartialEq)]
pub struct TextRun {
    pub text: String,
    pub size: f32,
    pub weight: f32,
    pub color: [f32; 4],
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct IconRun {
    pub data: &'static IconData,
    pub size: f32,
    pub color: [f32; 4],
}

impl IconRun {
    #[must_use]
    pub fn name(&self) -> Option<IconName> {
        IconName::ALL
            .into_iter()
            .find(|&name| std::ptr::eq(data(name), self.data))
    }
}

/// `controls` is not stored: `View` has no AccessKit id space, so the host passes the popup
/// `NodeId`
/// to `Aria::accesskit_node`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Aria {
    pub role: Role,
    pub expanded: Option<bool>,
    pub has_popup: Option<HasPopup>,
}

impl Aria {
    #[must_use]
    pub const fn new(role: Role) -> Self {
        Self {
            role,
            expanded: None,
            has_popup: None,
        }
    }

    #[must_use]
    pub const fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = Some(expanded);
        self
    }

    #[must_use]
    pub const fn has_popup(mut self, has_popup: HasPopup) -> Self {
        self.has_popup = Some(has_popup);
        self
    }

    /// Pass `controls` only while the popup node exists in the tree.
    #[must_use]
    pub fn accesskit_node(&self, controls: Option<AccessNodeId>) -> AccessNode {
        let mut node = AccessNode::new(self.role);
        if let Some(expanded) = self.expanded {
            node.set_expanded(expanded);
        }
        if let Some(has_popup) = self.has_popup {
            node.set_has_popup(has_popup);
        }
        if let Some(controls) = controls {
            node.push_controlled(controls);
        }
        node
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct View {
    pub layout: LayoutNode,
    pub paint: Paint,
    pub text: Option<TextRun>,
    pub icon: Option<IconRun>,
    pub target: Option<u32>,
    pub aria: Option<Aria>,
    pub children: Vec<Self>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Placed {
    pub node: NodeId,
    pub run: TextRun,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlacedAria {
    pub node: NodeId,
    pub aria: Aria,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlacedIcon {
    pub node: NodeId,
    pub run: IconRun,
}

#[derive(Debug, Clone)]
pub struct Built {
    pub tree: Tree,
    pub placed: Vec<Placed>,
    pub icons: Vec<PlacedIcon>,
    pub targets: Vec<Target>,
    pub aria: Vec<PlacedAria>,
    pub root: NodeId,
}

pub type Measure<'a> = &'a dyn Fn(&TextRun) -> [f32; 2];

pub(super) fn scaled(v: f32, k: f32) -> f32 {
    if v == AUTO || v >= f32::MAX / 2.0 {
        v
    } else {
        v * k
    }
}

#[derive(Default)]
pub(crate) struct Collect {
    pub(super) placed: Vec<Placed>,
    pub(super) icons: Vec<PlacedIcon>,
    pub(super) targets: Vec<Target>,
    pub(super) aria: Vec<PlacedAria>,
}
