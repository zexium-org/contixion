use crate::node::{AUTO, Align, Axis, Justify, LayoutKind, LayoutNode, NONE, Paint};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NodeId(pub u32);

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum TreeError {
    #[error("node {node}: kind {kind} is not supported")]
    UnsupportedKind { node: u32, kind: u32 },
    #[error("node {node}: field {field} has an invalid value")]
    InvalidValue { node: u32, field: &'static str },
    #[error("node count exceeds the u32 index range")]
    TooManyNodes,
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
    /// `id` の `nodes` 内の添字。`TreeBuilder` が発行した `NodeId` は常に範囲内。
    /// 他の木の `NodeId` は `NONE` に飽和し、`nodes` の範囲外になる。
    pub fn index(&self, id: NodeId) -> usize {
        self.index_of
            .get(id.0 as usize)
            .map_or(NONE as usize, |&index| index as usize)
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

    /// ノードの添字は `NONE` を除く `u32` の範囲に収める。
    ///
    /// # Errors
    ///
    /// 追加後の添字が範囲を超える場合、ノードを追加せず `TreeError::TooManyNodes` を返す。
    pub fn add(
        &mut self,
        parent: NodeId,
        node: LayoutNode,
        paint: Paint,
    ) -> Result<NodeId, TreeError> {
        let index = u32::try_from(self.nodes.len())
            .ok()
            .filter(|&index| index != NONE)
            .ok_or(TreeError::TooManyNodes)?;
        self.nodes.push(node);
        self.paints.push(paint);
        self.parents.push(parent.0);
        Ok(NodeId(index))
    }

    /// # Errors
    ///
    /// 未対応の `kind` または不正な値を持つノード、先行しない親を指すノードがある場合、
    /// そのノードの添字を含む `TreeError` を返す。
    pub fn build(self) -> Result<Tree, TreeError> {
        for (i, (n, &parent)) in self.nodes.iter().zip(&self.parents).enumerate() {
            let node = to_u32(i);
            validate(node, n)?;
            if i > 0 && parent >= node {
                return Err(TreeError::InvalidValue {
                    node,
                    field: "parent",
                });
            }
        }
        self.assemble().ok_or(TreeError::InvalidValue {
            node: 0,
            field: "structure",
        })
    }

    /// `build` の検証後に呼ぶ。親は子より前の添字を持つため、すべての添字参照は範囲内で成功する。
    fn assemble(self) -> Option<Tree> {
        let count = self.nodes.len();
        let mut children: Vec<Vec<u32>> = vec![Vec::new(); count];
        for (id, &p) in self.parents.iter().enumerate() {
            if p != NONE {
                children.get_mut(p as usize)?.push(to_u32(id));
            }
        }

        let mut index_of = vec![NONE; count];
        let mut sequence = Vec::with_capacity(count);
        let mut depth_of = Vec::with_capacity(count);
        let mut stack = vec![(0u32, 0u32)];
        while let Some((id, depth)) = stack.pop() {
            *index_of.get_mut(id as usize)? = to_u32(sequence.len());
            sequence.push(id);
            depth_of.push(depth);
            stack.extend(
                children
                    .get(id as usize)?
                    .iter()
                    .rev()
                    .map(|&c| (c, depth + 1)),
            );
        }

        let mut nodes = Vec::with_capacity(count);
        let mut child_list = Vec::with_capacity(count);
        let mut paints = Vec::with_capacity(count);
        for &id in &sequence {
            let at = id as usize;
            let mut n = *self.nodes.get(at)?;
            let kids = children.get(at)?;
            n.parent_index = match *self.parents.get(at)? {
                NONE => NONE,
                p => *index_of.get(p as usize)?,
            };
            n.child_start = to_u32(child_list.len());
            n.child_count = to_u32(kids.len());
            for &c in kids {
                child_list.push(*index_of.get(c as usize)?);
            }
            nodes.push(n);
            paints.push(*self.paints.get(at)?);
        }

        let level_count = depth_of.iter().max().map_or(0, |&d| d as usize + 1);
        let mut levels = vec![[0u32; 2]; level_count];
        for &d in &depth_of {
            levels.get_mut(d as usize)?[1] += 1;
        }
        let mut start = 0;
        for l in &mut levels {
            l[0] = start;
            start += l[1];
        }
        let mut cursor: Vec<u32> = levels.iter().map(|l| l[0]).collect();
        let mut order = vec![0u32; count];
        for (index, &d) in depth_of.iter().enumerate() {
            let next = cursor.get_mut(d as usize)?;
            *order.get_mut(*next as usize)? = to_u32(index);
            *next += 1;
        }

        Some(Tree {
            nodes,
            paints,
            children: child_list,
            order,
            levels,
            index_of,
        })
    }
}

/// ノード数は `TreeBuilder::add` が `NONE` 未満の添字に制限するため、変換は常に範囲内で成功する。
/// 範囲外は `NONE` に飽和させる。
fn to_u32(value: usize) -> u32 {
    u32::try_from(value).unwrap_or(NONE)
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
        || n.min
            .iter()
            .zip(&n.max)
            .any(|(&lo, &hi)| lo < 0.0 || lo > hi)
    {
        return bad("min/max");
    }
    // margin は位置の指定を兼ねるため、負を許す。
    if !finite_all(&n.margin) {
        return bad("margin");
    }
    for (field, values) in [("padding", &n.padding), ("border", &n.border)] {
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
    if !finite_all(&n.scroll) {
        return bad("scroll");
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
    fn preorder_links_and_levels() -> Result<(), TreeError> {
        let mut b = TreeBuilder::new(leaf(), Paint::default());
        let a = b.add(b.root(), leaf(), Paint::default())?;
        let c = b.add(b.root(), leaf(), Paint::default())?;
        let a1 = b.add(a, leaf(), Paint::default())?;
        let t = b.build()?;
        assert_eq!(
            (t.index(b_root()), t.index(a), t.index(a1), t.index(c)),
            (0, 1, 2, 3)
        );
        assert_eq!(t.children, vec![1, 3, 2]);
        let links = |i: usize| t.nodes.get(i).map(|n| (n.child_start, n.child_count));
        assert_eq!(links(0), Some((0, 2)));
        assert_eq!(links(1), Some((2, 1)));
        assert_eq!(t.nodes.get(2).map(|n| n.parent_index), Some(1));
        assert_eq!(t.levels, vec![[0, 1], [1, 2], [3, 1]]);
        assert_eq!(t.order, vec![0, 1, 3, 2]);
        Ok(())
    }

    fn b_root() -> NodeId {
        NodeId(0)
    }

    #[test]
    fn rejects_parent_that_does_not_precede() -> Result<(), TreeError> {
        let mut b = TreeBuilder::new(leaf(), Paint::default());
        b.add(NodeId(5), leaf(), Paint::default())?;
        assert_eq!(
            b.build().err(),
            Some(TreeError::InvalidValue {
                node: 1,
                field: "parent"
            })
        );
        Ok(())
    }

    #[test]
    fn rejects_grid_and_negative_size() {
        let grid = LayoutNode {
            kind: LayoutKind::Grid as u32,
            ..leaf()
        };
        assert_eq!(
            TreeBuilder::new(grid, Paint::default()).build().err(),
            Some(TreeError::UnsupportedKind { node: 0, kind: 2 })
        );
        let bad = LayoutNode {
            size: [-5.0, AUTO],
            ..leaf()
        };
        assert_eq!(
            TreeBuilder::new(bad, Paint::default()).build().err(),
            Some(TreeError::InvalidValue {
                node: 0,
                field: "size"
            })
        );
    }
}
