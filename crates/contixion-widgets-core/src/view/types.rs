use accesskit::{HasPopup, Node as AccessNode, NodeId as AccessNodeId, Role};
use contixion_icons::{IconData, IconName, data};
use contixion_layout::{AUTO, LayoutNode, NodeId, Paint, Tree};

use crate::host::Target;

pub const CLEAR: [f32; 4] = [0.0; 4];

/// オーバーレイ系ウィジェットのプレビュー寸法 (論理 px)。
pub const PREVIEW: [f32; 2] = [240.0, 140.0];

#[derive(Debug, Clone, PartialEq)]
pub struct TextRun {
    pub text: String,
    pub size: f32,
    pub weight: f32,
    pub color: [f32; 4],
}

/// アイコン。`size` は一辺、`color` は塗り。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct IconRun {
    pub data: &'static IconData,
    pub size: f32,
    pub color: [f32; 4],
}

impl IconRun {
    /// アイコン集の名前。`View::mask` の独自データは `None`。
    #[must_use]
    pub fn name(&self) -> Option<IconName> {
        IconName::ALL
            .into_iter()
            .find(|&name| std::ptr::eq(data(name), self.data))
    }
}

/// ノードのアクセシビリティ注釈。ホストは `Built::aria` から AccessKit のツリーを組む。
///
/// `controls` (`aria-controls`) はここに持たない。`View` には AccessKit の `NodeId` の空間がなく、
/// `target` の `tag` はホストが決めるため、開く側と開かれる側の対応付けはホストが行い、
/// `Aria::accesskit_node` へ開かれる側の `NodeId` を渡す。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Aria {
    pub role: Role,
    /// `aria-expanded`。開閉を持たないノードでは `None`。
    pub expanded: Option<bool>,
    /// `aria-haspopup`。ポップアップを開かないノードでは `None`。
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

    /// AccessKit のノードへ変換する。`controls` は開かれる側のポップアップの `NodeId` で、
    /// そのノードがツリーに存在するときだけ渡す (閉じていて存在しない場合は `None`)。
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
    /// ヒット判定の対象にする `tag`。`hit_test` が返す。
    pub target: Option<u32>,
    /// アクセシビリティ注釈。`Built::aria` へ記録される。
    pub aria: Option<Aria>,
    pub children: Vec<Self>,
}

/// テキストを持つノードと、そのテキスト。
#[derive(Debug, Clone, PartialEq)]
pub struct Placed {
    pub node: NodeId,
    pub run: TextRun,
}

/// `aria` を持つノードと、その注釈。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlacedAria {
    pub node: NodeId,
    pub aria: Aria,
}

/// アイコンを持つノードと、そのアイコン。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlacedIcon {
    pub node: NodeId,
    pub run: IconRun,
}

/// `View::build` の結果。
#[derive(Debug, Clone)]
pub struct Built {
    pub tree: Tree,
    pub placed: Vec<Placed>,
    pub icons: Vec<PlacedIcon>,
    /// `View::target` を持つノード。前順。
    pub targets: Vec<Target>,
    /// `View::aria` を持つノード。前順。
    pub aria: Vec<PlacedAria>,
    /// ビューの根のノード。
    pub root: NodeId,
}

/// テキストの [幅, 高さ] を返す。
pub type Measure<'a> = &'a dyn Fn(&TextRun) -> [f32; 2];

pub(super) fn scaled(v: f32, k: f32) -> f32 {
    if v == AUTO || v >= f32::MAX / 2.0 {
        v
    } else {
        v * k
    }
}

/// `attach` が前順に集める注釈。
#[derive(Default)]
pub(crate) struct Collect {
    pub(super) placed: Vec<Placed>,
    pub(super) icons: Vec<PlacedIcon>,
    pub(super) targets: Vec<Target>,
    pub(super) aria: Vec<PlacedAria>,
}
