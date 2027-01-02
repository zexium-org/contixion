use super::*;

fn timeline(tracks: usize, clips: usize) -> Result<Tree, TreeError> {
    let root = LayoutNode {
        kind: LayoutKind::Stack as u32,
        axis: Axis::Column as u32,
        align: Align::Stretch as u32,
        ..LayoutNode::default()
    };
    let mut b = TreeBuilder::new(root, Paint::solid(WHITE));
    let track = LayoutNode {
        kind: LayoutKind::Stack as u32,
        axis: Axis::Row as u32,
        size: [AUTO, 8.0],
        gap: 1.0,
        ..LayoutNode::default()
    };
    for t in 0..tracks {
        let tr = b.add(b.root(), track, Paint::solid([0.9, 0.9, 0.9, 1.0]))?;
        for c in 0..clips {
            let node = LayoutNode {
                size: [6.0 + exact(c % 5), 7.0],
                ..LayoutNode::default()
            };
            let paint = Paint {
                corner_radius: [2.0; 4],
                shadow_color: [0.0, 0.0, 0.0, 0.3],
                shadow_blur: 1.5,
                fill_end: [0.2, 0.4, 0.9, 1.0],
                ..Paint::solid([0.9, exact(t % 7).mul_add(0.1, 0.3), 0.2, 1.0])
            };
            b.add(tr, node, paint)?;
        }
    }
    b.build()
}

#[test]
fn ten_thousand_rects_match_cpu_and_fit_tile_lists() -> TestResult {
    let tree = timeline(100, 100)?;
    assert_eq!(tree.nodes.len(), 10_101);
    let Some(result) = with_renderer(|mut r| -> TestResult {
        let size = [1920, 1080];
        r.load(&tree, size)?;
        r.draw_and_wait()?;
        assert_eq!(r.dropped_tile_entries()?, 0);
        assert_layout_eq(&tree, &r.read_layout()?, [1920.0, 1080.0]);
        Ok(())
    }) else {
        return Ok(());
    };
    result
}

fn assert_layout_eq(tree: &Tree, gpu: &contixion_layout::Layout, viewport: [f32; 2]) {
    eprintln!(
        "layout nodes={} gpu_rects_nonzero={} gpu_rects[..2]={:?} gpu_clips[..2]={:?}",
        tree.nodes.len(),
        gpu.rects
            .iter()
            .filter(|r| r.width != 0.0 || r.height != 0.0)
            .count(),
        &gpu.rects[..gpu.rects.len().min(2)],
        &gpu.clips[..gpu.clips.len().min(2)],
    );
    let cpu = compute(tree, viewport);
    let count = tree.nodes.len();
    assert_eq!(cpu.rects.len(), count);
    assert_eq!(gpu.rects.len(), count);
    assert_eq!(cpu.clips.len(), count);
    assert_eq!(gpu.clips.len(), count);
    assert_eq!(tree.paints.len(), count);
    let nodes = cpu
        .rects
        .iter()
        .zip(&gpu.rects)
        .zip(cpu.clips.iter().zip(&gpu.clips))
        .zip(&tree.paints);
    for (i, (((&a, &b), (&c, &d)), paint)) in nodes.enumerate() {
        for (x, y, name) in [
            (a.x, b.x, "x"),
            (a.y, b.y, "y"),
            (a.width, b.width, "w"),
            (a.height, b.height, "h"),
        ] {
            assert!((x - y).abs() <= 0.01, "node {i} {name}: cpu {x} gpu {y}");
        }
        for (x, y) in [(c.x0, d.x0), (c.y0, d.y0), (c.x1, d.x1), (c.y1, d.y1)] {
            assert!((x - y).abs() <= 0.01, "node {i} clip: cpu {c:?} gpu {d:?}");
        }
        let bounds = paint.bounds(&a);
        let ex = bounds[2].min(c.x1) - bounds[0].max(c.x0);
        let ey = bounds[3].min(c.y1) - bounds[1].max(c.y0);
        if ex.abs() > 0.02 && ey.abs() > 0.02 {
            assert_eq!(c.visible, d.visible, "node {i} visible");
        }
    }
}

#[derive(Debug, Clone)]
struct Spec {
    parent: usize,
    kind: u32,
    axis: u32,
    align: u32,
    justify: u32,
    size: [Option<u8>; 2],
    min: [u8; 2],
    max: [Option<u8>; 2],
    margin: [u8; 4],
    padding: [u8; 4],
    border: [u8; 4],
    gap: u8,
    grow: u8,
    shrink: u8,
    basis: Option<u8>,
    shadow: bool,
    scroll: [u8; 2],
}

fn spec() -> impl Strategy<Value = Spec> {
    let opt = || prop::option::of(0u8..120);
    (
        (
            any::<usize>(),
            prop::sample::select(vec![0u32, 1, 1, 4]),
            0u32..2,
            0u32..4,
            0u32..4,
        ),
        ([opt(), opt()], [0u8..20, 0u8..20], [opt(), opt()]),
        (
            [0u8..12, 0u8..12, 0u8..12, 0u8..12],
            [0u8..12, 0u8..12, 0u8..12, 0u8..12],
            [0u8..4, 0u8..4, 0u8..4, 0u8..4],
        ),
        (
            0u8..8,
            0u8..4,
            0u8..4,
            opt(),
            any::<bool>(),
            [0u8..60, 0u8..60],
        ),
    )
        .prop_map(
            |(
                (parent, kind, axis, align, justify),
                (size, min, max),
                (margin, padding, border),
                (gap, grow, shrink, basis, shadow, scroll),
            )| Spec {
                parent,
                kind,
                axis,
                align,
                justify,
                size,
                min,
                max,
                margin,
                padding,
                border,
                gap,
                grow,
                shrink,
                basis,
                shadow,
                scroll,
            },
        )
}

fn build(specs: &[Spec]) -> Result<Tree, TreeError> {
    let f = |v: u8| f32::from(v);
    let arr = |a: [u8; 4]| a.map(f);
    let mut ids: Vec<NodeId> = Vec::new();
    let mut builder: Option<TreeBuilder> = None;
    for (i, s) in specs.iter().enumerate() {
        let [min_x, min_y] = s.min;
        let [max_x, max_y] = s.max;
        let node = LayoutNode {
            kind: s.kind,
            axis: s.axis,
            align: s.align,
            justify: s.justify,
            size: s.size.map(|v| v.map_or(AUTO, f)),
            min: s.min.map(f),
            max: [(max_x, min_x), (max_y, min_y)]
                .map(|(m, lo)| m.map_or(f32::MAX, |m| f32::from(m) + f32::from(lo))),
            margin: arr(s.margin),
            padding: arr(s.padding),
            border: arr(s.border),
            gap: f(s.gap),
            grow: f(s.grow),
            shrink: f(s.shrink),
            basis: s.basis.map_or(AUTO, f),
            scroll: s.scroll.map(f),
            ..LayoutNode::default()
        };
        let paint = Paint {
            shadow_color: if s.shadow {
                [0.0, 0.0, 0.0, 0.5]
            } else {
                [0.0; 4]
            },
            shadow_blur: 3.0,
            shadow_offset: [2.0, 1.0],
            ..Paint::solid([0.5, 0.5, 0.5, 1.0])
        };
        match &mut builder {
            None => {
                let b = TreeBuilder::new(node, paint);
                ids.push(b.root());
                builder = Some(b);
            }
            Some(b) => {
                let Some(&parent) = ids.get(s.parent % i) else {
                    continue;
                };
                ids.push(b.add(parent, node, paint)?);
            }
        }
    }
    builder
        .unwrap_or_else(|| TreeBuilder::new(LayoutNode::default(), Paint::default()))
        .build()
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 64,
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct(
            "tests/gpu.proptest-regressions",
        ))),
        ..ProptestConfig::default()
    })]

    #[test]
    fn gpu_layout_matches_cpu_within_0_01_px(
        specs in prop::collection::vec(spec(), 1..40),
        view in (50u32..600, 50u32..600),
    ) {
        if let Some(result) = with_renderer(|mut r| -> TestResult {
            let tree = build(&specs)?;
            r.load(&tree, <[u32; 2]>::from(view))?;
            r.draw_and_wait()?;
            assert_layout_eq(&tree, &r.read_layout()?, [exact(view.0), exact(view.1)]);
            Ok(())
        }) {
            result.map_err(|e| TestCaseError::fail(e.to_string()))?;
        }
    }
}

#[test]
fn justify_variants_match_cpu() -> TestResult {
    let Some(result) = with_renderer(|mut r| -> TestResult {
        for justify in [
            Justify::Start,
            Justify::Center,
            Justify::End,
            Justify::SpaceBetween,
        ] {
            let root = LayoutNode {
                kind: LayoutKind::Stack as u32,
                justify: justify as u32,
                gap: 3.0,
                ..LayoutNode::default()
            };
            let mut b = TreeBuilder::new(root, Paint::default());
            for w in [10.0, 20.0, 30.0] {
                b.add(
                    b.root(),
                    LayoutNode {
                        size: [w, 5.0],
                        grow: 0.0,
                        ..LayoutNode::default()
                    },
                    Paint::solid(RED),
                )?;
            }
            let tree = b.build()?;
            r.load(&tree, [200, 50])?;
            r.draw_and_wait()?;
            assert_layout_eq(&tree, &r.read_layout()?, [200.0, 50.0]);
        }
        Ok(())
    }) else {
        return Ok(());
    };
    result
}

#[test]
fn wide_stack_matches_cpu_for_shrink_and_grow() -> TestResult {
    let Some(result) = with_renderer(|mut r| -> TestResult {
        for (count, justify, grow) in [
            (5000, Justify::Center, 0.0),
            (300, Justify::End, 0.0),
            (300, Justify::SpaceBetween, 0.0),
            (700, Justify::Start, 1.0),
        ] {
            let root = LayoutNode {
                kind: LayoutKind::Stack as u32,
                justify: justify as u32,
                gap: 0.5,
                ..LayoutNode::default()
            };
            let mut b = TreeBuilder::new(root, Paint::default());
            for c in 0..count {
                let node = LayoutNode {
                    size: [1.0 + exact(c % 7), 5.0],
                    margin: [0.25, 0.0, 0.25, 0.0],
                    grow: grow * exact(1 + c % 3),
                    ..LayoutNode::default()
                };
                b.add(b.root(), node, Paint::solid(RED))?;
            }
            let tree = b.build()?;
            r.load(&tree, [1920, 64])?;
            r.draw_and_wait()?;
            assert_layout_eq(&tree, &r.read_layout()?, [1920.0, 64.0]);
        }
        Ok(())
    }) else {
        return Ok(());
    };
    result
}

#[test]
fn clip_scroll_matches_cpu() -> TestResult {
    let Some(result) = with_renderer(|mut r| -> TestResult {
        let clip = LayoutNode {
            kind: LayoutKind::Clip as u32,
            scroll: [13.0, 7.5],
            ..boxed(2.0, 3.0, 30.0, 20.0)
        };
        let mut b = base();
        let c = b.add(b.root(), clip, Paint::solid(WHITE))?;
        let content = b.add(c, boxed(1.0, 1.0, 90.0, 80.0), Paint::solid(GREEN))?;
        b.add(content, boxed(5.0, 6.0, 10.0, 10.0), Paint::solid(RED))?;
        b.add(b.root(), boxed(0.0, 40.0, 10.0, 10.0), Paint::solid(BLUE))?;
        let tree = b.build()?;
        r.load(&tree, [64, 64])?;
        r.draw_and_wait()?;
        assert_layout_eq(&tree, &r.read_layout()?, [64.0, 64.0]);
        Ok(())
    }) else {
        return Ok(());
    };
    result
}

/// The GPU `LayoutNode` word count must match the CPU size. Does not use the GPU.
#[test]
fn shader_node_struct_matches_layout_node_size() {
    let body = include_str!("../../src/renderer/types.rs")
        .split("pub struct LayoutNode {")
        .nth(1)
        .and_then(|rest| rest.split('}').next())
        .unwrap_or_default();
    let words: usize = body
        .lines()
        .filter_map(|line| line.split_once(':'))
        .map(|(_, ty)| ty.trim().trim_end_matches(','))
        .map(|ty| {
            ty.strip_prefix("[f32; ")
                .and_then(|inner| inner.strip_suffix(']'))
                .map_or(1, |count| count.trim().parse().unwrap_or(0))
        })
        .sum();
    assert_eq!(words * 4, std::mem::size_of::<LayoutNode>());
}
