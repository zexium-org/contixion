use crate::node::{AUTO, Align, Axis, Justify, LayoutKind, LayoutNode, NONE, Paint};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NodeId(pub u32);

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum TreeError {
    #[error("node {node}: kind {kind} is not supported")]
    UnsupportedKind { node: u32, kind: u32 },
    #[error("node {node}: field {field} has an invalid value")]
    InvalidValue { node: u32, field: &'static str },
}

/// UI ツリー。ノードは深さ優先の前順で並び、添字順が描画順 (後が前面) になる。
#[derive(Debug, Clone)]
pub struct Tree {
    pub nodes: Vec<LayoutNode>,
    pub paints: Vec<Paint>,
    /// 親ごとに子の添字を連続して並べた配列。範囲は `LayoutNode::child_start` / `child_count`。
    pub children: Vec<u32>,
    /// 深さごとに連続して並べたノード添字。各深さの内部は前順。
    pub order: Vec<u32>,
    /// `order` 内の深さごとの範囲 [開始, 個数]。
    pub levels: Vec<[u32; 2]>,
    index_of: Vec<u32>,
}

impl Tree {
    #[must_use]
    pub fn index(&self, id: NodeId) -> usize {
        self.index_of[id.0 as usize] as usize
    }
}

pub struct TreeBuilder {
    nodes: Vec<LayoutNode>,
    paints: Vec<Paint>,
    parents: Vec<u32>,
}

impl TreeBuilder {
    #[must_use]
    pub fn new(root: LayoutNode, paint: Paint) -> Self {
        Self {
            nodes: vec![root],
            paints: vec![paint],
            parents: vec![NONE],
        }
    }

    #[must_use]
    pub const fn root(&self) -> NodeId {
        NodeId(0)
    }

    /// # Panics
    ///
    /// ノード数が `u32::MAX` を超えると panic する。
    pub fn add(&mut self, parent: NodeId, node: LayoutNode, paint: Paint) -> NodeId {
        self.nodes.push(node);
        self.paints.push(paint);
        self.parents.push(parent.0);
        NodeId(to_u32(self.nodes.len()) - 1)
    }

    /// # Errors
    ///
    /// 未対応の `kind` または不正な値を持つノードがある場合、そのノードの添字を含む `TreeError` を返す。
    pub fn build(self) -> Result<Tree, TreeError> {
        for (i, n) in self.nodes.iter().enumerate() {
            validate(to_u32(i), n)?;
        }
        let count = self.nodes.len();
        let mut children = vec![Vec::new(); count];
        for (id, &p) in self.parents.iter().enumerate() {
            if p != NONE {
                children[p as usize].push(to_u32(id));
            }
        }

        let mut index_of = vec![NONE; count];
        let mut sequence = Vec::with_capacity(count);
        let mut depth_of = Vec::with_capacity(count);
        let mut stack = vec![(0u32, 0u32)];
        while let Some((id, depth)) = stack.pop() {
            index_of[id as usize] = to_u32(sequence.len());
            sequence.push(id);
            depth_of.push(depth);
            for &c in children[id as usize].iter().rev() {
                stack.push((c, depth + 1));
            }
        }

        let mut nodes = Vec::with_capacity(count);
        let mut child_list = Vec::with_capacity(count);
        let mut paints = Vec::with_capacity(count);
        for &id in &sequence {
            let mut n = self.nodes[id as usize];
            let kids = &children[id as usize];
            n.parent_index = match self.parents[id as usize] {
                NONE => NONE,
                p => index_of[p as usize],
            };
            n.child_start = to_u32(child_list.len());
            n.child_count = to_u32(kids.len());
            child_list.extend(kids.iter().map(|&c| index_of[c as usize]));
            nodes.push(n);
            paints.push(self.paints[id as usize]);
        }

        let level_count = depth_of.iter().max().map_or(0, |&d| d as usize + 1);
        let mut levels = vec![[0u32; 2]; level_count];
        for &d in &depth_of {
            levels[d as usize][1] += 1;
        }
        let mut start = 0;
        for l in &mut levels {
            l[0] = start;
            start += l[1];
        }
        let mut cursor: Vec<u32> = levels.iter().map(|l| l[0]).collect();
        let mut order = vec![0u32; count];
        for (index, &d) in depth_of.iter().enumerate() {
            order[cursor[d as usize] as usize] = to_u32(index);
            cursor[d as usize] += 1;
        }

        Ok(Tree {
            nodes,
            paints,
            children: child_list,
            order,
            levels,
            index_of,
        })
    }
}

/// ノード数は `TreeBuilder::add` が `u32` の範囲に制限する。添字の変換はすべてこの範囲内で行う。
fn to_u32(value: usize) -> u32 {
    u32::try_from(value).expect("ノード数が u32 の範囲を超えた")
}

fn finite_all(values: &[f32]) -> bool {
    values.iter().all(|v| v.is_finite())
}

fn validate(node: u32, n: &LayoutNode) -> Result<(), TreeError> {
    let bad = |field| Err(TreeError::InvalidValue { node, field });
    if n.kind == LayoutKind::Grid as u32 || n.kind == LayoutKind::Layer as u32 {
        return Err(TreeError::UnsupportedKind { node, kind: n.kind });
    }
    if n.kind > LayoutKind::Clip as u32 {
        return bad("kind");
    }
    if n.axis > Axis::Column as u32 {
        return bad("axis");
    }
    if n.align > Align::Stretch as u32 {
        return bad("align");
    }
    if n.justify > Justify::SpaceBetween as u32 {
        return bad("justify");
    }
    if !finite_all(&n.size) || n.size.iter().any(|&v| v != AUTO && v < 0.0) {
        return bad("size");
    }
    if !finite_all(&n.min)
        || !finite_all(&n.max)
        || (0..2).any(|a| n.min[a] < 0.0 || n.min[a] > n.max[a])
    {
        return bad("min/max");
    }
    for (field, values) in [
        ("padding", &n.padding),
        ("margin", &n.margin),
        ("border", &n.border),
    ] {
        if !finite_all(values) || values.iter().any(|&v| v < 0.0) {
            return bad(field);
        }
    }
    if !n.gap.is_finite() || n.gap < 0.0 {
        return bad("gap");
    }
    if !n.grow.is_finite() || n.grow < 0.0 || !n.shrink.is_finite() || n.shrink < 0.0 {
        return bad("grow/shrink");
    }
    if !n.basis.is_finite() || (n.basis != AUTO && n.basis < 0.0) {
        return bad("basis");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn leaf() -> LayoutNode {
        LayoutNode::default()
    }

    #[test]
    fn preorder_links_and_levels() {
        let mut b = TreeBuilder::new(leaf(), Paint::default());
        let a = b.add(b.root(), leaf(), Paint::default());
        let c = b.add(b.root(), leaf(), Paint::default());
        let a1 = b.add(a, leaf(), Paint::default());
        let t = b.build().unwrap();
        assert_eq!(
            (t.index(b_root()), t.index(a), t.index(a1), t.index(c)),
            (0, 1, 2, 3)
        );
        assert_eq!(t.children, vec![1, 3, 2]);
        assert_eq!((t.nodes[0].child_start, t.nodes[0].child_count), (0, 2));
        assert_eq!((t.nodes[1].child_start, t.nodes[1].child_count), (2, 1));
        assert_eq!(t.nodes[2].parent_index, 1);
        assert_eq!(t.levels, vec![[0, 1], [1, 2], [3, 1]]);
        assert_eq!(t.order, vec![0, 1, 3, 2]);
    }

    fn b_root() -> NodeId {
        NodeId(0)
    }

    #[test]
    fn rejects_grid_and_negative_size() {
        let grid = LayoutNode {
            kind: LayoutKind::Grid as u32,
            ..leaf()
        };
        assert_eq!(
            TreeBuilder::new(grid, Paint::default())
                .build()
                .unwrap_err(),
            TreeError::UnsupportedKind { node: 0, kind: 2 }
        );
        let bad = LayoutNode {
            size: [-5.0, AUTO],
            ..leaf()
        };
        assert_eq!(
            TreeBuilder::new(bad, Paint::default()).build().unwrap_err(),
            TreeError::InvalidValue {
                node: 0,
                field: "size"
            }
        );
    }
}
