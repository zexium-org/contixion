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
        for &index in &tree.order[level[0] as usize..(level[0] + level[1]) as usize] {
            natural[index as usize] = measure(nodes, &tree.children, &natural, index as usize);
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
        for &index in &tree.order[level[0] as usize..(level[0] + level[1]) as usize] {
            if nodes[index as usize].parent_index == NONE {
                let node = &nodes[index as usize];
                let pick = |axis: usize| {
                    let extent = if node.size[axis] == AUTO {
                        viewport[axis]
                    } else {
                        node.size[axis]
                    };
                    extent.max(node.min[axis]).min(node.max[axis])
                };
                rects[index as usize] = LayoutRect {
                    x: 0.0,
                    y: 0.0,
                    width: pick(0),
                    height: pick(1),
                };
            }
            place(nodes, &tree.children, &natural, &mut rects, index as usize);
        }
    }
    rects
}

#[must_use]
pub fn clip(tree: &Tree, rects: &[LayoutRect], viewport: [f32; 2]) -> Vec<ClipRect> {
    let nodes = &tree.nodes;
    (0..nodes.len())
        .map(|index| {
            let mut bounds = [0.0, 0.0, viewport[0], viewport[1]];
            let mut ancestor = nodes[index].parent_index;
            while ancestor != NONE {
                if nodes[ancestor as usize].kind == LayoutKind::Clip as u32 {
                    let rect = &rects[ancestor as usize];
                    bounds[0] = bounds[0].max(rect.x);
                    bounds[1] = bounds[1].max(rect.y);
                    bounds[2] = bounds[2].min(rect.x + rect.width);
                    bounds[3] = bounds[3].min(rect.y + rect.height);
                }
                ancestor = nodes[ancestor as usize].parent_index;
            }
            let paint = tree.paints[index].bounds(&rects[index]);
            let visible = paint[2].min(bounds[2]) > paint[0].max(bounds[0])
                && paint[3].min(bounds[3]) > paint[1].max(bounds[1]);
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

fn children<'a>(
    nodes: &'a [LayoutNode],
    list: &'a [u32],
    parent: usize,
) -> impl Iterator<Item = usize> + 'a {
    let start = nodes[parent].child_start as usize;
    list[start..start + nodes[parent].child_count as usize]
        .iter()
        .map(|&child| child as usize)
}

fn base_main(node: &LayoutNode, natural: [f32; 2], axis: usize) -> f32 {
    if node.basis == AUTO {
        natural[axis]
    } else {
        node.basis.max(node.min[axis]).min(node.max[axis])
    }
}

fn measure(nodes: &[LayoutNode], list: &[u32], natural: &[[f32; 2]], index: usize) -> [f32; 2] {
    let node = &nodes[index];
    let mut content = [0.0f32; 2];
    if node.kind == LayoutKind::Stack as u32 {
        let main_axis = node.axis as usize;
        let cross_axis = 1 - main_axis;
        let (mut sum, mut cross, mut count) = (0.0f32, 0.0f32, 0.0f32);
        for child in children(nodes, list, index) {
            let margin = &nodes[child].margin;
            sum += base_main(&nodes[child], natural[child], main_axis)
                + margin[main_axis]
                + margin[main_axis + 2];
            cross =
                cross.max(natural[child][cross_axis] + margin[cross_axis] + margin[cross_axis + 2]);
            count += 1.0;
        }
        content[main_axis] = if count > 0.0 {
            sum + node.gap * (count - 1.0)
        } else {
            0.0
        };
        content[cross_axis] = cross;
    } else {
        for child in children(nodes, list, index) {
            let margin = &nodes[child].margin;
            content[0] = content[0].max(natural[child][0] + margin[0] + margin[2]);
            content[1] = content[1].max(natural[child][1] + margin[1] + margin[3]);
        }
    }
    let pad = [
        node.padding[0] + node.padding[2] + node.border[0] + node.border[2],
        node.padding[1] + node.padding[3] + node.border[1] + node.border[3],
    ];
    let pick = |axis: usize| {
        let extent = if node.size[axis] == AUTO {
            content[axis] + pad[axis]
        } else {
            node.size[axis]
        };
        extent.max(node.min[axis]).min(node.max[axis])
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
    size.max(node.min[axis]).min(node.max[axis])
}

fn place(
    nodes: &[LayoutNode],
    list: &[u32],
    natural: &[[f32; 2]],
    rects: &mut [LayoutRect],
    index: usize,
) {
    let node = &nodes[index];
    let rect = rects[index];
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
        for child in children(nodes, list, index) {
            let margin = &nodes[child].margin;
            rects[child] = LayoutRect {
                x: origin[0] + margin[0],
                y: origin[1] + margin[1],
                width: natural[child][0],
                height: natural[child][1],
            };
        }
        return;
    }

    place_stack(nodes, list, natural, rects, index, origin, inner);
}

fn place_stack(
    nodes: &[LayoutNode],
    list: &[u32],
    natural: &[[f32; 2]],
    rects: &mut [LayoutRect],
    index: usize,
    origin: [f32; 2],
    inner: [f32; 2],
) {
    let node = &nodes[index];
    let main_axis = node.axis as usize;
    let cross_axis = 1 - main_axis;
    let (mut count, mut sum, mut grow, mut shrink_weight) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
    for child in children(nodes, list, index) {
        let base = base_main(&nodes[child], natural[child], main_axis);
        let margin = &nodes[child].margin;
        sum += base + margin[main_axis] + margin[main_axis + 2];
        grow += nodes[child].grow;
        shrink_weight += nodes[child].shrink * base;
        count += 1.0;
    }
    let gaps = if count > 0.0 {
        node.gap * (count - 1.0)
    } else {
        0.0
    };
    let free = inner[main_axis] - sum - gaps;

    let mut used = 0.0f32;
    for child in children(nodes, list, index) {
        let margin = &nodes[child].margin;
        used += main_size(
            &nodes[child],
            natural[child],
            main_axis,
            free,
            grow,
            shrink_weight,
        ) + margin[main_axis]
            + margin[main_axis + 2];
    }
    let leftover = (inner[main_axis] - used - gaps).max(0.0);
    let (mut pos, mut extra) = (0.0f32, 0.0f32);
    if node.justify == Justify::Center as u32 {
        pos = leftover / 2.0;
    } else if node.justify == Justify::End as u32 {
        pos = leftover;
    } else if node.justify == Justify::SpaceBetween as u32 && count > 1.0 {
        extra = leftover / (count - 1.0);
    }

    for child in children(nodes, list, index) {
        let child_node = &nodes[child];
        let margin = &child_node.margin;
        let main_extent = main_size(
            child_node,
            natural[child],
            main_axis,
            free,
            grow,
            shrink_weight,
        );
        let avail = (inner[cross_axis] - margin[cross_axis] - margin[cross_axis + 2]).max(0.0);
        let cross = if node.align == Align::Stretch as u32 && child_node.size[cross_axis] == AUTO {
            avail
                .max(child_node.min[cross_axis])
                .min(child_node.max[cross_axis])
        } else {
            natural[child][cross_axis]
        };
        let room =
            (inner[cross_axis] - (cross + margin[cross_axis] + margin[cross_axis + 2])).max(0.0);
        let offset = if node.align == Align::Center as u32 {
            room / 2.0
        } else if node.align == Align::End as u32 {
            room
        } else {
            0.0
        };
        let main_pos = origin[main_axis] + pos + margin[main_axis];
        let cross_pos = origin[cross_axis] + offset + margin[cross_axis];
        rects[child] = if main_axis == Axis::Row as usize {
            LayoutRect {
                x: main_pos,
                y: cross_pos,
                width: main_extent,
                height: cross,
            }
        } else {
            LayoutRect {
                x: cross_pos,
                y: main_pos,
                width: cross,
                height: main_extent,
            }
        };
        pos += margin[main_axis] + main_extent + margin[main_axis + 2] + node.gap + extra;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::node::Paint;
    use crate::tree::TreeBuilder;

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
        layout(&b.build().unwrap(), vp)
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
        assert_eq!(rects_of(b, [800.0, 600.0])[0], rect(0.0, 0.0, 800.0, 600.0));
    }

    #[test]
    fn row_gap_padding_margin() {
        let root = LayoutNode {
            padding: [10.0, 20.0, 0.0, 0.0],
            gap: 5.0,
            ..stack(Axis::Row)
        };
        let mut b = TreeBuilder::new(root, Paint::default());
        let r = b.root();
        b.add(r, sized(30.0, 40.0), Paint::default());
        b.add(
            r,
            LayoutNode {
                margin: [2.0, 3.0, 4.0, 0.0],
                ..sized(10.0, 10.0)
            },
            Paint::default(),
        );
        let out = rects_of(b, [200.0, 100.0]);
        assert_eq!(out[1], rect(10.0, 20.0, 30.0, 40.0));
        assert_eq!(out[2], rect(10.0 + 30.0 + 5.0 + 2.0, 23.0, 10.0, 10.0));
    }

    #[test]
    fn grow_distributes_free_space_by_ratio() {
        let mut b = TreeBuilder::new(stack(Axis::Row), Paint::default());
        let r = b.root();
        b.add(
            r,
            LayoutNode {
                grow: 1.0,
                ..sized(0.0, 10.0)
            },
            Paint::default(),
        );
        b.add(
            r,
            LayoutNode {
                grow: 3.0,
                ..sized(0.0, 10.0)
            },
            Paint::default(),
        );
        let out = rects_of(b, [100.0, 50.0]);
        assert_eq!((out[1].width, out[2].width, out[2].x), (25.0, 75.0, 25.0));
    }

    #[test]
    fn shrink_reduces_by_base_weight() {
        let mut b = TreeBuilder::new(stack(Axis::Column), Paint::default());
        let r = b.root();
        b.add(r, sized(10.0, 60.0), Paint::default());
        b.add(r, sized(10.0, 60.0), Paint::default());
        let out = rects_of(b, [100.0, 100.0]);
        assert_eq!((out[1].height, out[2].height, out[2].y), (50.0, 50.0, 50.0));
    }

    #[test]
    fn justify_and_align() {
        let root = LayoutNode {
            justify: Justify::SpaceBetween as u32,
            align: Align::End as u32,
            ..stack(Axis::Row)
        };
        let mut b = TreeBuilder::new(root, Paint::default());
        let r = b.root();
        b.add(r, sized(10.0, 10.0), Paint::default());
        b.add(r, sized(10.0, 20.0), Paint::default());
        let out = rects_of(b, [100.0, 50.0]);
        assert_eq!(out[1], rect(0.0, 40.0, 10.0, 10.0));
        assert_eq!(out[2], rect(90.0, 30.0, 10.0, 20.0));
    }

    #[test]
    fn stretch_fills_cross_axis_for_auto_size() {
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
        );
        assert_eq!(rects_of(b, [100.0, 50.0])[1], rect(0.0, 0.0, 10.0, 50.0));
    }

    #[test]
    fn auto_size_wraps_content_with_border() {
        let outer = LayoutNode {
            border: [1.0; 4],
            padding: [2.0; 4],
            ..LayoutNode::default()
        };
        let mut b = TreeBuilder::new(LayoutNode::default(), Paint::default());
        let o = b.add(b.root(), outer, Paint::default());
        b.add(o, sized(10.0, 20.0), Paint::default());
        let out = rects_of(b, [100.0, 100.0]);
        assert_eq!(out[1], rect(0.0, 0.0, 16.0, 26.0));
        assert_eq!(out[2], rect(3.0, 3.0, 10.0, 20.0));
    }

    #[test]
    fn clip_intersects_ancestor_clip_rects() {
        let clip_node = LayoutNode {
            kind: LayoutKind::Clip as u32,
            ..sized(50.0, 50.0)
        };
        let mut b = TreeBuilder::new(LayoutNode::default(), Paint::default());
        let c = b.add(b.root(), clip_node, Paint::solid([1.0; 4]));
        b.add(
            c,
            LayoutNode {
                margin: [60.0, 0.0, 0.0, 0.0],
                ..sized(10.0, 10.0)
            },
            Paint::solid([1.0; 4]),
        );
        b.add(c, sized(10.0, 10.0), Paint::solid([1.0; 4]));
        let t = b.build().unwrap();
        let out = compute(&t, [100.0, 100.0]);
        assert_eq!(out.clips[2].visible, 0);
        assert_eq!(out.clips[3].visible, 1);
        assert_eq!(
            out.clips[3],
            ClipRect {
                x0: 0.0,
                y0: 0.0,
                x1: 50.0,
                y1: 50.0,
                visible: 1
            }
        );
        assert_eq!(out.clips[1].visible, 1);
    }
}
