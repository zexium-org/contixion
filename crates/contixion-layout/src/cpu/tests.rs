use super::{Layout, clip, compute, layout};
use crate::node::Paint;
use crate::node::{AUTO, Align, Axis, ClipRect, Justify, LayoutKind, LayoutNode, LayoutRect};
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

#[test]
fn negative_margin_places_child_outside_the_origin() -> Result<(), TreeError> {
    let holder = LayoutNode {
        kind: LayoutKind::Clip as u32,
        ..LayoutNode::default()
    };
    let mut b = TreeBuilder::new(LayoutNode::default(), Paint::default());
    let c = b.add(b.root(), holder, Paint::default())?;
    b.add(
        c,
        LayoutNode {
            margin: [-11.0, -82.0, 0.0, 0.0],
            ..sized(5.0, 100.0)
        },
        Paint::default(),
    )?;
    let out = rects_of(b, [100.0, 100.0]);
    assert_eq!(out.get(1), Some(&rect(0.0, 0.0, 0.0, 18.0)));
    assert_eq!(out.get(2), Some(&rect(-11.0, -82.0, 5.0, 100.0)));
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
fn box_stretch_fills_auto_child_and_keeps_sized_child() -> Result<(), TreeError> {
    let holder = LayoutNode {
        kind: LayoutKind::Box as u32,
        align: Align::Stretch as u32,
        ..sized(64.0, 48.0)
    };
    let mut b = TreeBuilder::new(LayoutNode::default(), Paint::default());
    let c = b.add(b.root(), holder, Paint::default())?;
    // 寸法未指定の子は内側いっぱい、明示寸法の子 (ツールチップ等) はそのまま。
    b.add(c, LayoutNode::default(), Paint::default())?;
    b.add(
        c,
        LayoutNode {
            margin: [40.0, 11.0, 0.0, 0.0],
            ..sized(30.0, 26.0)
        },
        Paint::default(),
    )?;
    let out = rects_of(b, [100.0, 100.0]);
    assert_eq!(out.get(2), Some(&rect(0.0, 0.0, 64.0, 48.0)));
    assert_eq!(out.get(3), Some(&rect(40.0, 11.0, 30.0, 26.0)));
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
