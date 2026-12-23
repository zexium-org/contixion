//! CPU 参照実装。`contixion-gpu` の `layout` / `clip` パスと同一の演算順序で計算する。
#![expect(
    clippy::suboptimal_flops,
    reason = "GPU パスと同一の演算順序を保つため、融合積和 (mul_add) を使わない"
)]

use crate::node::{AUTO, Align, Axis, ClipRect, Justify, LayoutKind, LayoutNode, LayoutRect, NONE};
use crate::tree::Tree;

#[derive(Debug, Clone)]
pub struct Layout {
    pub rects: Vec<LayoutRect>,
    pub clips: Vec<ClipRect>,
}

/// `Tree::build` が検証済みの木に対する走査の対象。
///
/// 添字は `TreeBuilder` が親が子に先行する順で採番するため、木の範囲内に収まる。
/// 範囲外の添字は読み飛ばし、書き込まない。
struct Child<'a> {
    index: usize,
    node: &'a LayoutNode,
    natural: [f32; 2],
}

#[must_use]
pub fn compute(tree: &Tree, viewport: [f32; 2]) -> Layout {
    let rects = layout(tree, viewport);
    let clips = clip(tree, &rects, viewport);
    Layout { rects, clips }
}

#[must_use]
pub fn layout(tree: &Tree, viewport: [f32; 2]) -> Vec<LayoutRect> {
    let nodes = &tree.nodes;
    let mut natural = vec![[0.0f32; 2]; nodes.len()];
    for level in tree.levels.iter().rev() {
        for &index in level_order(tree, *level) {
            let measured = measure(nodes, &tree.children, &natural, index as usize);
            if let Some(slot) = natural.get_mut(index as usize) {
                *slot = measured;
            }
        }
    }
    let mut rects = vec![
        LayoutRect {
            x: 0.0,
            y: 0.0,
            width: 0.0,
            height: 0.0
        };
        nodes.len()
    ];
    for level in &tree.levels {
        for &index in level_order(tree, *level) {
            let Some(node) = nodes.get(index as usize) else {
                continue;
            };
            if node.parent_index == NONE {
                let pick = |axis: usize| {
                    let extent = if lane(node.size, axis) == AUTO {
                        lane(viewport, axis)
                    } else {
                        lane(node.size, axis)
                    };
                    extent.max(lane(node.min, axis)).min(lane(node.max, axis))
                };
                set(
                    &mut rects,
                    index as usize,
                    LayoutRect {
                        x: 0.0,
                        y: 0.0,
                        width: pick(0),
                        height: pick(1),
                    },
                );
            }
            place(nodes, &tree.children, &natural, &mut rects, index as usize);
        }
    }
    rects
}

/// 出力の長さは `tree.nodes`、`tree.paints`、`rects` のうち最短に一致する。
#[must_use]
pub fn clip(tree: &Tree, rects: &[LayoutRect], viewport: [f32; 2]) -> Vec<ClipRect> {
    let nodes = &tree.nodes;
    nodes
        .iter()
        .zip(&tree.paints)
        .zip(rects)
        .map(|((node, paint), rect)| {
            let mut bounds = [0.0, 0.0, lane(viewport, 0), lane(viewport, 1)];
            let mut ancestor = node.parent_index;
            // `Tree` の field は公開のため、build 後に親循環へ改変され得る。
            // 祖先は高々ノード数までしか辿らない (正規の木では深さ以下)。
            let mut steps = nodes.len();
            while steps > 0 {
                steps -= 1;
                let Some(parent) = nodes.get(ancestor as usize) else {
                    break;
                };
                if parent.kind == LayoutKind::Clip as u32
                    && let Some(clipper) = rects.get(ancestor as usize)
                {
                    bounds[0] = bounds[0].max(clipper.x);
                    bounds[1] = bounds[1].max(clipper.y);
                    bounds[2] = bounds[2].min(clipper.x + clipper.width);
                    bounds[3] = bounds[3].min(clipper.y + clipper.height);
                }
                ancestor = parent.parent_index;
            }
            let painted = paint.bounds(rect);
            let visible = painted[2].min(bounds[2]) > painted[0].max(bounds[0])
                && painted[3].min(bounds[3]) > painted[1].max(bounds[1]);
            ClipRect {
                x0: bounds[0],
                y0: bounds[1],
                x1: bounds[2],
                y1: bounds[3],
                visible: u32::from(visible),
            }
        })
        .collect()
}

/// 軸・辺の添字による固定長配列の読み出し。
///
/// 添字は `Axis` (0 | 1) とそれに 2 を加えた値に限られ、`Tree::build` が `axis` を検証済みのため範囲内。
/// 範囲外は 0.0 を返す。
fn lane<const N: usize>(values: [f32; N], index: usize) -> f32 {
    values.get(index).copied().unwrap_or_default()
}

/// 主軸・交差軸の値から `[x, y]` の並びへ戻す。
const fn oriented(main_axis: usize, main: f32, cross: f32) -> [f32; 2] {
    if main_axis == Axis::Row as usize {
        [main, cross]
    } else {
        [cross, main]
    }
}

fn set(rects: &mut [LayoutRect], index: usize, rect: LayoutRect) {
    if let Some(slot) = rects.get_mut(index) {
        *slot = rect;
    }
}

fn level_order(tree: &Tree, level: [u32; 2]) -> &[u32] {
    tree.order
        .get(level[0] as usize..level[0].saturating_add(level[1]) as usize)
        .unwrap_or_default()
}

fn children<'a>(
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

fn base_main(node: &LayoutNode, natural: [f32; 2], axis: usize) -> f32 {
    if node.basis == AUTO {
        lane(natural, axis)
    } else {
        node.basis
            .max(lane(node.min, axis))
            .min(lane(node.max, axis))
    }
}

fn measure(nodes: &[LayoutNode], list: &[u32], natural: &[[f32; 2]], index: usize) -> [f32; 2] {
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

fn main_size(
    node: &LayoutNode,
    natural: [f32; 2],
    axis: usize,
    free: f32,
    grow: f32,
    shrink_weight: f32,
) -> f32 {
    let base = base_main(node, natural, axis);
    let size = if free > 0.0 && grow > 0.0 {
        base + free * node.grow / grow
    } else if free < 0.0 && shrink_weight > 0.0 {
        base + free * (node.shrink * base) / shrink_weight
    } else {
        base
    };
    size.max(lane(node.min, axis)).min(lane(node.max, axis))
}

fn place(
    nodes: &[LayoutNode],
    list: &[u32],
    natural: &[[f32; 2]],
    rects: &mut [LayoutRect],
    index: usize,
) {
    let (Some(node), Some(&rect)) = (nodes.get(index), rects.get(index)) else {
        return;
    };
    let origin = [
        rect.x + node.padding[0] + node.border[0],
        rect.y + node.padding[1] + node.border[1],
    ];
    let inner = [
        (rect.width - (node.padding[0] + node.padding[2] + node.border[0] + node.border[2]))
            .max(0.0),
        (rect.height - (node.padding[1] + node.padding[3] + node.border[1] + node.border[3]))
            .max(0.0),
    ];

    if node.kind != LayoutKind::Stack as u32 {
        let shift = if node.kind == LayoutKind::Clip as u32 {
            node.scroll
        } else {
            [0.0; 2]
        };
        let origin = [origin[0] - shift[0], origin[1] - shift[1]];
        for child in children(nodes, list, natural, node) {
            set(
                rects,
                child.index,
                LayoutRect {
                    x: origin[0] + child.node.margin[0],
                    y: origin[1] + child.node.margin[1],
                    width: child.natural[0],
                    height: child.natural[1],
                },
            );
        }
        return;
    }

    place_stack(nodes, list, natural, rects, node, origin, inner);
}

fn place_stack(
    nodes: &[LayoutNode],
    list: &[u32],
    natural: &[[f32; 2]],
    rects: &mut [LayoutRect],
    node: &LayoutNode,
    origin: [f32; 2],
    inner: [f32; 2],
) {
    let main_axis = node.axis as usize;
    let cross_axis = 1 - main_axis;
    let (mut count, mut sum, mut grow, mut shrink_weight) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
    for child in children(nodes, list, natural, node) {
        let base = base_main(child.node, child.natural, main_axis);
        let margin = child.node.margin;
        sum += base + lane(margin, main_axis) + lane(margin, main_axis + 2);
        grow += child.node.grow;
        shrink_weight += child.node.shrink * base;
        count += 1.0;
    }
    let gaps = if count > 0.0 {
        node.gap * (count - 1.0)
    } else {
        0.0
    };
    let free = lane(inner, main_axis) - sum - gaps;

    let mut used = 0.0f32;
    for child in children(nodes, list, natural, node) {
        let margin = child.node.margin;
        used += main_size(
            child.node,
            child.natural,
            main_axis,
            free,
            grow,
            shrink_weight,
        ) + lane(margin, main_axis)
            + lane(margin, main_axis + 2);
    }
    let leftover = (lane(inner, main_axis) - used - gaps).max(0.0);
    let (mut pos, mut extra) = (0.0f32, 0.0f32);
    if node.justify == Justify::Center as u32 {
        pos = leftover / 2.0;
    } else if node.justify == Justify::End as u32 {
        pos = leftover;
    } else if node.justify == Justify::SpaceBetween as u32 && count > 1.0 {
        extra = leftover / (count - 1.0);
    }

    for child in children(nodes, list, natural, node) {
        let child_node = child.node;
        let margin = child_node.margin;
        let main_extent = main_size(
            child_node,
            child.natural,
            main_axis,
            free,
            grow,
            shrink_weight,
        );
        let avail =
            (lane(inner, cross_axis) - lane(margin, cross_axis) - lane(margin, cross_axis + 2))
                .max(0.0);
        let cross =
            if node.align == Align::Stretch as u32 && lane(child_node.size, cross_axis) == AUTO {
                avail
                    .max(lane(child_node.min, cross_axis))
                    .min(lane(child_node.max, cross_axis))
            } else {
                lane(child.natural, cross_axis)
            };
        let room = (lane(inner, cross_axis)
            - (cross + lane(margin, cross_axis) + lane(margin, cross_axis + 2)))
        .max(0.0);
        let offset = if node.align == Align::Center as u32 {
            room / 2.0
        } else if node.align == Align::End as u32 {
            room
        } else {
            0.0
        };
        let main_pos = lane(origin, main_axis) + pos + lane(margin, main_axis);
        let cross_pos = lane(origin, cross_axis) + offset + lane(margin, cross_axis);
        let [x, y] = oriented(main_axis, main_pos, cross_pos);
        let [width, height] = oriented(main_axis, main_extent, cross);
        set(
            rects,
            child.index,
            LayoutRect {
                x,
                y,
                width,
                height,
            },
        );
        pos +=
            lane(margin, main_axis) + main_extent + lane(margin, main_axis + 2) + node.gap + extra;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::node::Paint;
    use crate::tree::{TreeBuilder, TreeError};

    fn sized(w: f32, h: f32) -> LayoutNode {
        LayoutNode {
            size: [w, h],
            ..LayoutNode::default()
        }
    }

    fn stack(axis: Axis) -> LayoutNode {
        LayoutNode {
            kind: LayoutKind::Stack as u32,
            axis: axis as u32,
            ..LayoutNode::default()
        }
    }

    fn rects_of(b: TreeBuilder, vp: [f32; 2]) -> Vec<LayoutRect> {
        b.build()
            .map_or_else(|_| Vec::new(), |tree| layout(&tree, vp))
    }

    fn rect(x: f32, y: f32, w: f32, h: f32) -> LayoutRect {
        LayoutRect {
            x,
            y,
            width: w,
            height: h,
        }
    }

    #[test]
    fn root_fills_viewport() {
        let b = TreeBuilder::new(LayoutNode::default(), Paint::default());
        assert_eq!(
            rects_of(b, [800.0, 600.0]).first(),
            Some(&rect(0.0, 0.0, 800.0, 600.0))
        );
    }

    #[test]
    fn row_gap_padding_margin() -> Result<(), TreeError> {
        let root = LayoutNode {
            padding: [10.0, 20.0, 0.0, 0.0],
            gap: 5.0,
            ..stack(Axis::Row)
        };
        let mut b = TreeBuilder::new(root, Paint::default());
        let r = b.root();
        b.add(r, sized(30.0, 40.0), Paint::default())?;
        b.add(
            r,
            LayoutNode {
                margin: [2.0, 3.0, 4.0, 0.0],
                ..sized(10.0, 10.0)
            },
            Paint::default(),
        )?;
        let out = rects_of(b, [200.0, 100.0]);
        assert_eq!(out.get(1), Some(&rect(10.0, 20.0, 30.0, 40.0)));
        assert_eq!(
            out.get(2),
            Some(&rect(10.0 + 30.0 + 5.0 + 2.0, 23.0, 10.0, 10.0))
        );
        Ok(())
    }

    #[test]
    fn grow_distributes_free_space_by_ratio() -> Result<(), TreeError> {
        let mut b = TreeBuilder::new(stack(Axis::Row), Paint::default());
        let r = b.root();
        b.add(
            r,
            LayoutNode {
                grow: 1.0,
                ..sized(0.0, 10.0)
            },
            Paint::default(),
        )?;
        b.add(
            r,
            LayoutNode {
                grow: 3.0,
                ..sized(0.0, 10.0)
            },
            Paint::default(),
        )?;
        let out = rects_of(b, [100.0, 50.0]);
        let widths: Vec<(f32, f32)> = out.iter().skip(1).map(|r| (r.width, r.x)).collect();
        assert_eq!(widths, [(25.0, 0.0), (75.0, 25.0)]);
        Ok(())
    }

    #[test]
    fn shrink_reduces_by_base_weight() -> Result<(), TreeError> {
        let mut b = TreeBuilder::new(stack(Axis::Column), Paint::default());
        let r = b.root();
        b.add(r, sized(10.0, 60.0), Paint::default())?;
        b.add(r, sized(10.0, 60.0), Paint::default())?;
        let out = rects_of(b, [100.0, 100.0]);
        let heights: Vec<(f32, f32)> = out.iter().skip(1).map(|r| (r.height, r.y)).collect();
        assert_eq!(heights, [(50.0, 0.0), (50.0, 50.0)]);
        Ok(())
    }

    #[test]
    fn justify_and_align() -> Result<(), TreeError> {
        let root = LayoutNode {
            justify: Justify::SpaceBetween as u32,
            align: Align::End as u32,
            ..stack(Axis::Row)
        };
        let mut b = TreeBuilder::new(root, Paint::default());
        let r = b.root();
        b.add(r, sized(10.0, 10.0), Paint::default())?;
        b.add(r, sized(10.0, 20.0), Paint::default())?;
        let out = rects_of(b, [100.0, 50.0]);
        assert_eq!(out.get(1), Some(&rect(0.0, 40.0, 10.0, 10.0)));
        assert_eq!(out.get(2), Some(&rect(90.0, 30.0, 10.0, 20.0)));
        Ok(())
    }

    #[test]
    fn stretch_fills_cross_axis_for_auto_size() -> Result<(), TreeError> {
        let root = LayoutNode {
            align: Align::Stretch as u32,
            ..stack(Axis::Row)
        };
        let mut b = TreeBuilder::new(root, Paint::default());
        let r = b.root();
        b.add(
            r,
            LayoutNode {
                size: [10.0, AUTO],
                ..LayoutNode::default()
            },
            Paint::default(),
        )?;
        assert_eq!(
            rects_of(b, [100.0, 50.0]).get(1),
            Some(&rect(0.0, 0.0, 10.0, 50.0))
        );
        Ok(())
    }

    #[test]
    fn auto_size_wraps_content_with_border() -> Result<(), TreeError> {
        let outer = LayoutNode {
            border: [1.0; 4],
            padding: [2.0; 4],
            ..LayoutNode::default()
        };
        let mut b = TreeBuilder::new(LayoutNode::default(), Paint::default());
        let o = b.add(b.root(), outer, Paint::default())?;
        b.add(o, sized(10.0, 20.0), Paint::default())?;
        let out = rects_of(b, [100.0, 100.0]);
        assert_eq!(out.get(1), Some(&rect(0.0, 0.0, 16.0, 26.0)));
        assert_eq!(out.get(2), Some(&rect(3.0, 3.0, 10.0, 20.0)));
        Ok(())
    }

    #[test]
    fn clip_intersects_ancestor_clip_rects() -> Result<(), TreeError> {
        let clip_node = LayoutNode {
            kind: LayoutKind::Clip as u32,
            ..sized(50.0, 50.0)
        };
        let mut b = TreeBuilder::new(LayoutNode::default(), Paint::default());
        let c = b.add(b.root(), clip_node, Paint::solid([1.0; 4]))?;
        b.add(
            c,
            LayoutNode {
                margin: [60.0, 0.0, 0.0, 0.0],
                ..sized(10.0, 10.0)
            },
            Paint::solid([1.0; 4]),
        )?;
        b.add(c, sized(10.0, 10.0), Paint::solid([1.0; 4]))?;
        let t = b.build()?;
        let out = compute(&t, [100.0, 100.0]);
        assert_eq!(out.clips.get(2).map(|c| c.visible), Some(0));
        assert_eq!(out.clips.get(3).map(|c| c.visible), Some(1));
        assert_eq!(
            out.clips.get(3),
            Some(&ClipRect {
                x0: 0.0,
                y0: 0.0,
                x1: 50.0,
                y1: 50.0,
                visible: 1
            })
        );
        assert_eq!(out.clips.get(1).map(|c| c.visible), Some(1));
        Ok(())
    }

    fn scrolled(kind: LayoutKind, scroll: [f32; 2]) -> Result<Layout, TreeError> {
        let holder = LayoutNode {
            kind: kind as u32,
            scroll,
            ..sized(50.0, 50.0)
        };
        let mut b = TreeBuilder::new(LayoutNode::default(), Paint::default());
        let c = b.add(b.root(), holder, Paint::solid([1.0; 4]))?;
        let content = b.add(
            c,
            LayoutNode {
                margin: [3.0, 4.0, 0.0, 0.0],
                ..sized(200.0, 300.0)
            },
            Paint::solid([1.0; 4]),
        )?;
        b.add(content, sized(10.0, 10.0), Paint::solid([1.0; 4]))?;
        Ok(compute(&b.build()?, [100.0, 100.0]))
    }

    #[test]
    fn clip_scroll_moves_descendants_and_keeps_clip_rect() -> Result<(), TreeError> {
        let out = scrolled(LayoutKind::Clip, [7.0, 11.0])?;
        assert_eq!(out.rects.get(1), Some(&rect(0.0, 0.0, 50.0, 50.0)));
        assert_eq!(out.rects.get(2), Some(&rect(-4.0, -7.0, 200.0, 300.0)));
        assert_eq!(out.rects.get(3), Some(&rect(-4.0, -7.0, 10.0, 10.0)));
        assert_eq!(
            out.clips.get(2).map(|c| (c.x0, c.y0, c.x1, c.y1)),
            Some((0.0, 0.0, 50.0, 50.0))
        );
        Ok(())
    }

    #[test]
    fn scroll_is_ignored_unless_kind_is_clip() -> Result<(), TreeError> {
        let out = scrolled(LayoutKind::Box, [7.0, 11.0])?;
        assert_eq!(out.rects.get(2), Some(&rect(3.0, 4.0, 200.0, 300.0)));
        Ok(())
    }

    #[test]
    fn non_finite_scroll_is_rejected() {
        let mut b = TreeBuilder::new(LayoutNode::default(), Paint::default());
        let added = b.add(
            b.root(),
            LayoutNode {
                scroll: [f32::NAN, 0.0],
                ..LayoutNode::default()
            },
            Paint::default(),
        );
        assert!(added.is_ok());
        assert_eq!(
            b.build().err(),
            Some(TreeError::InvalidValue {
                node: 1,
                field: "scroll"
            })
        );
    }

    #[test]
    fn mutated_parent_cycle_does_not_hang_clip() -> Result<(), TreeError> {
        let mut b = TreeBuilder::new(LayoutNode::default(), Paint::default());
        b.add(b.root(), LayoutNode::default(), Paint::default())?;
        let mut tree = b.build()?;
        // 公開 field 経由の改変で自己循環を作る。
        tree.nodes[0].parent_index = 0;
        tree.nodes[1].parent_index = 1;
        let rects = layout(&tree, [100.0, 100.0]);
        assert_eq!(clip(&tree, &rects, [100.0, 100.0]).len(), 2);
        Ok(())
    }

    #[test]
    fn mutated_levels_do_not_overflow() -> Result<(), TreeError> {
        let b = TreeBuilder::new(LayoutNode::default(), Paint::default());
        let mut tree = b.build()?;
        tree.levels = vec![[u32::MAX, 1]];
        assert_eq!(layout(&tree, [100.0, 100.0]).len(), 1);
        Ok(())
    }
}
