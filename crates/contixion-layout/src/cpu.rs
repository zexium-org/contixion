//! CPU 参照実装。`contixion-gpu` の `layout` / `clip` パスと同一の演算順序で計算する。

use crate::node::{AUTO, Align, Axis, ClipRect, Justify, LayoutKind, LayoutNode, LayoutRect, NONE};
use crate::tree::Tree;

#[derive(Debug, Clone)]
pub struct Layout {
    pub rects: Vec<LayoutRect>,
    pub clips: Vec<ClipRect>,
}

pub fn compute(tree: &Tree, viewport: [f32; 2]) -> Layout {
    let rects = layout(tree, viewport);
    let clips = clip(tree, &rects, viewport);
    Layout { rects, clips }
}

pub fn layout(tree: &Tree, viewport: [f32; 2]) -> Vec<LayoutRect> {
    let nodes = &tree.nodes;
    let mut natural = vec![[0.0f32; 2]; nodes.len()];
    for level in tree.levels.iter().rev() {
        for &i in &tree.order[level[0] as usize..(level[0] + level[1]) as usize] {
            natural[i as usize] = measure(nodes, &tree.children, &natural, i as usize);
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
        for &i in &tree.order[level[0] as usize..(level[0] + level[1]) as usize] {
            if nodes[i as usize].parent_index == NONE {
                let n = &nodes[i as usize];
                let pick = |k: usize| {
                    let v = if n.size[k] != AUTO {
                        n.size[k]
                    } else {
                        viewport[k]
                    };
                    v.max(n.min[k]).min(n.max[k])
                };
                rects[i as usize] = LayoutRect {
                    x: 0.0,
                    y: 0.0,
                    width: pick(0),
                    height: pick(1),
                };
            }
            place(nodes, &tree.children, &natural, &mut rects, i as usize);
        }
    }
    rects
}

pub fn clip(tree: &Tree, rects: &[LayoutRect], viewport: [f32; 2]) -> Vec<ClipRect> {
    let nodes = &tree.nodes;
    (0..nodes.len())
        .map(|i| {
            let mut c = [0.0, 0.0, viewport[0], viewport[1]];
            let mut p = nodes[i].parent_index;
            while p != NONE {
                if nodes[p as usize].kind == LayoutKind::Clip as u32 {
                    let r = &rects[p as usize];
                    c[0] = c[0].max(r.x);
                    c[1] = c[1].max(r.y);
                    c[2] = c[2].min(r.x + r.width);
                    c[3] = c[3].min(r.y + r.height);
                }
                p = nodes[p as usize].parent_index;
            }
            let b = tree.paints[i].bounds(&rects[i]);
            let visible = b[2].min(c[2]) > b[0].max(c[0]) && b[3].min(c[3]) > b[1].max(c[1]);
            ClipRect {
                x0: c[0],
                y0: c[1],
                x1: c[2],
                y1: c[3],
                visible: visible as u32,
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
        .map(|&c| c as usize)
}

fn base_main(n: &LayoutNode, natural: &[f32; 2], axis: usize) -> f32 {
    if n.basis != AUTO {
        n.basis.max(n.min[axis]).min(n.max[axis])
    } else {
        natural[axis]
    }
}

fn measure(nodes: &[LayoutNode], list: &[u32], natural: &[[f32; 2]], i: usize) -> [f32; 2] {
    let n = &nodes[i];
    let mut content = [0.0f32; 2];
    if n.kind == LayoutKind::Stack as u32 {
        let a = n.axis as usize;
        let b = 1 - a;
        let (mut sum, mut cross, mut count) = (0.0f32, 0.0f32, 0.0f32);
        for c in children(nodes, list, i) {
            let m = &nodes[c].margin;
            sum += base_main(&nodes[c], &natural[c], a) + m[a] + m[a + 2];
            cross = cross.max(natural[c][b] + m[b] + m[b + 2]);
            count += 1.0;
        }
        content[a] = if count > 0.0 {
            sum + n.gap * (count - 1.0)
        } else {
            0.0
        };
        content[b] = cross;
    } else {
        for c in children(nodes, list, i) {
            let m = &nodes[c].margin;
            content[0] = content[0].max(natural[c][0] + m[0] + m[2]);
            content[1] = content[1].max(natural[c][1] + m[1] + m[3]);
        }
    }
    let pad = [
        n.padding[0] + n.padding[2] + n.border[0] + n.border[2],
        n.padding[1] + n.padding[3] + n.border[1] + n.border[3],
    ];
    let pick = |k: usize| {
        let v = if n.size[k] != AUTO {
            n.size[k]
        } else {
            content[k] + pad[k]
        };
        v.max(n.min[k]).min(n.max[k])
    };
    [pick(0), pick(1)]
}

fn main_size(
    n: &LayoutNode,
    natural: &[f32; 2],
    a: usize,
    free: f32,
    grow: f32,
    shrink_weight: f32,
) -> f32 {
    let base = base_main(n, natural, a);
    let s = if free > 0.0 && grow > 0.0 {
        base + free * n.grow / grow
    } else if free < 0.0 && shrink_weight > 0.0 {
        base + free * (n.shrink * base) / shrink_weight
    } else {
        base
    };
    s.max(n.min[a]).min(n.max[a])
}

fn place(
    nodes: &[LayoutNode],
    list: &[u32],
    natural: &[[f32; 2]],
    rects: &mut [LayoutRect],
    i: usize,
) {
    let n = &nodes[i];
    let r = rects[i];
    let ix = r.x + n.padding[0] + n.border[0];
    let iy = r.y + n.padding[1] + n.border[1];
    let iw = (r.width - (n.padding[0] + n.padding[2] + n.border[0] + n.border[2])).max(0.0);
    let ih = (r.height - (n.padding[1] + n.padding[3] + n.border[1] + n.border[3])).max(0.0);

    if n.kind != LayoutKind::Stack as u32 {
        for c in children(nodes, list, i) {
            let m = &nodes[c].margin;
            rects[c] = LayoutRect {
                x: ix + m[0],
                y: iy + m[1],
                width: natural[c][0],
                height: natural[c][1],
            };
        }
        return;
    }

    let a = n.axis as usize;
    let b = 1 - a;
    let origin = [ix, iy];
    let inner = [iw, ih];
    let (mut count, mut sum, mut grow, mut shrink_weight) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
    for c in children(nodes, list, i) {
        let base = base_main(&nodes[c], &natural[c], a);
        let m = &nodes[c].margin;
        sum += base + m[a] + m[a + 2];
        grow += nodes[c].grow;
        shrink_weight += nodes[c].shrink * base;
        count += 1.0;
    }
    let gaps = if count > 0.0 {
        n.gap * (count - 1.0)
    } else {
        0.0
    };
    let free = inner[a] - sum - gaps;

    let mut used = 0.0f32;
    for c in children(nodes, list, i) {
        let m = &nodes[c].margin;
        used += main_size(&nodes[c], &natural[c], a, free, grow, shrink_weight) + m[a] + m[a + 2];
    }
    let leftover = (inner[a] - used - gaps).max(0.0);
    let (mut pos, mut extra) = (0.0f32, 0.0f32);
    if n.justify == Justify::Center as u32 {
        pos = leftover / 2.0;
    } else if n.justify == Justify::End as u32 {
        pos = leftover;
    } else if n.justify == Justify::SpaceBetween as u32 && count > 1.0 {
        extra = leftover / (count - 1.0);
    }

    for c in children(nodes, list, i) {
        let cn = &nodes[c];
        let m = &cn.margin;
        let s = main_size(cn, &natural[c], a, free, grow, shrink_weight);
        let avail = (inner[b] - m[b] - m[b + 2]).max(0.0);
        let cross = if n.align == Align::Stretch as u32 && cn.size[b] == AUTO {
            avail.max(cn.min[b]).min(cn.max[b])
        } else {
            natural[c][b]
        };
        let room = (inner[b] - (cross + m[b] + m[b + 2])).max(0.0);
        let offset = if n.align == Align::Center as u32 {
            room / 2.0
        } else if n.align == Align::End as u32 {
            room
        } else {
            0.0
        };
        let main_pos = origin[a] + pos + m[a];
        let cross_pos = origin[b] + offset + m[b];
        rects[c] = if a == Axis::Row as usize {
            LayoutRect {
                x: main_pos,
                y: cross_pos,
                width: s,
                height: cross,
            }
        } else {
            LayoutRect {
                x: cross_pos,
                y: main_pos,
                width: cross,
                height: s,
            }
        };
        pos += m[a] + s + m[a + 2] + n.gap + extra;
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
            [
                out.clips[3].x0,
                out.clips[3].y0,
                out.clips[3].x1,
                out.clips[3].y1
            ],
            [0.0, 0.0, 50.0, 50.0]
        );
        assert_eq!(out.clips[1].visible, 1);
    }
}
