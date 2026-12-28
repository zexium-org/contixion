use crate::node::{AUTO, Axis, LayoutKind, LayoutNode, LayoutRect};
use crate::tree::Tree;

///
/// 添字は `TreeBuilder` が親が子に先行する順で採番するため、木の範囲内に収まる。
/// 範囲外の添字は読み飛ばし、書き込まない。
pub(super) struct Child<'a> {
    pub(super) index: usize,
    pub(super) node: &'a LayoutNode,
    pub(super) natural: [f32; 2],
}

/// 軸・辺の添字による固定長配列の読み出し。
///
/// 添字は `Axis` (0 | 1) とそれに 2 を加えた値に限られ、`Tree::build` が `axis` を検証済みのため範囲内。
/// 範囲外は 0.0 を返す。
pub(super) fn lane<const N: usize>(values: [f32; N], index: usize) -> f32 {
    values.get(index).copied().unwrap_or_default()
}

/// 主軸・交差軸の値から `[x, y]` の並びへ戻す。
pub(super) const fn oriented(main_axis: usize, main: f32, cross: f32) -> [f32; 2] {
    if main_axis == Axis::Row as usize {
        [main, cross]
    } else {
        [cross, main]
    }
}

pub(super) fn set(rects: &mut [LayoutRect], index: usize, rect: LayoutRect) {
    if let Some(slot) = rects.get_mut(index) {
        *slot = rect;
    }
}

pub(super) fn level_order(tree: &Tree, level: [u32; 2]) -> &[u32] {
    tree.order
        .get(level[0] as usize..level[0].saturating_add(level[1]) as usize)
        .unwrap_or_default()
}

pub(super) fn children<'a>(
    nodes: &'a [LayoutNode],
    list: &'a [u32],
    natural: &'a [[f32; 2]],
    parent: &'a LayoutNode,
) -> impl Iterator<Item = Child<'a>> + 'a {
    let start = parent.child_start as usize;
    list.get(start..start + parent.child_count as usize)
        .unwrap_or_default()
        .iter()
        .filter_map(move |&child| {
            let index = child as usize;
            Some(Child {
                index,
                node: nodes.get(index)?,
                natural: *natural.get(index)?,
            })
        })
}

pub(super) fn base_main(node: &LayoutNode, natural: [f32; 2], axis: usize) -> f32 {
    if node.basis == AUTO {
        lane(natural, axis)
    } else {
        node.basis
            .max(lane(node.min, axis))
            .min(lane(node.max, axis))
    }
}

pub(super) fn measure(
    nodes: &[LayoutNode],
    list: &[u32],
    natural: &[[f32; 2]],
    index: usize,
) -> [f32; 2] {
    let Some(node) = nodes.get(index) else {
        return [0.0; 2];
    };
    let content = if node.kind == LayoutKind::Stack as u32 {
        let main_axis = node.axis as usize;
        let cross_axis = 1 - main_axis;
        let (mut sum, mut cross, mut count) = (0.0f32, 0.0f32, 0.0f32);
        for child in children(nodes, list, natural, node) {
            let margin = child.node.margin;
            sum += base_main(child.node, child.natural, main_axis)
                + lane(margin, main_axis)
                + lane(margin, main_axis + 2);
            cross = cross.max(
                lane(child.natural, cross_axis)
                    + lane(margin, cross_axis)
                    + lane(margin, cross_axis + 2),
            );
            count += 1.0;
        }
        let main = if count > 0.0 {
            sum + node.gap * (count - 1.0)
        } else {
            0.0
        };
        oriented(main_axis, main, cross)
    } else {
        let mut content = [0.0f32; 2];
        for child in children(nodes, list, natural, node) {
            let margin = child.node.margin;
            content[0] = content[0].max(child.natural[0] + margin[0] + margin[2]);
            content[1] = content[1].max(child.natural[1] + margin[1] + margin[3]);
        }
        content
    };
    let pad = [
        node.padding[0] + node.padding[2] + node.border[0] + node.border[2],
        node.padding[1] + node.padding[3] + node.border[1] + node.border[3],
    ];
    let pick = |axis: usize| {
        let extent = if lane(node.size, axis) == AUTO {
            lane(content, axis) + lane(pad, axis)
        } else {
            lane(node.size, axis)
        };
        extent.max(lane(node.min, axis)).min(lane(node.max, axis))
    };
    [pick(0), pick(1)]
}
