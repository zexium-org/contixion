//! GPU 出力の検証。アダプタがない環境では `CONTIXION_REQUIRE_GPU=1` のとき失敗、未設定のとき skip。

use std::sync::OnceLock;

use contixion_gpu::{Gpu, Renderer, RendererError};
use contixion_layout::{
    AUTO, Align, Axis, Justify, LayoutKind, LayoutNode, NodeId, Paint, Tree, TreeBuilder,
    TreeError, compute,
};
use proptest::prelude::*;
use proptest::test_runner::FileFailurePersistence;

type TestResult = Result<(), Box<dyn std::error::Error>>;

/// 値は i16 の範囲内 (テスト入力は 0..=100 程度)。
fn exact<T: TryInto<i16>>(value: T) -> f32 {
    value.try_into().map_or(f32::NAN, f32::from)
}

fn gpu() -> Option<&'static Gpu> {
    static GPU: OnceLock<Option<Gpu>> = OnceLock::new();
    GPU.get_or_init(|| match pollster::block_on(Gpu::request()) {
        Ok(g) => {
            eprintln!("adapter: {:?}", g.adapter_info);
            Some(g)
        }
        Err(e) => {
            assert!(
                std::env::var_os("CONTIXION_REQUIRE_GPU").is_none(),
                "no GPU: {e}"
            );
            eprintln!("skip: no GPU: {e}");
            None
        }
    })
    .as_ref()
}

fn renderer() -> Option<Renderer> {
    gpu().map(|g| Renderer::new(g.device.clone(), g.queue.clone()))
}

const WHITE: [f32; 4] = [1.0, 1.0, 1.0, 1.0];
const RED: [f32; 4] = [1.0, 0.0, 0.0, 1.0];
const GREEN: [f32; 4] = [0.0, 1.0, 0.0, 1.0];
const BLUE: [f32; 4] = [0.0, 0.0, 1.0, 1.0];
const BLACK: [f32; 4] = [0.0, 0.0, 0.0, 1.0];

fn boxed(x: f32, y: f32, w: f32, h: f32) -> LayoutNode {
    LayoutNode {
        size: [w, h],
        margin: [x, y, 0.0, 0.0],
        ..LayoutNode::default()
    }
}

struct Scene {
    pixels: Vec<u8>,
    width: usize,
}

impl Scene {
    fn px(&self, x: usize, y: usize) -> [u8; 4] {
        let i = (y * self.width + x) * 4;
        std::array::from_fn(|k| self.pixels.get(i + k).copied().unwrap_or_default())
    }
}

fn render(tree: &Tree, size: [u32; 2]) -> Result<Option<Scene>, RendererError> {
    let Some(mut r) = renderer() else {
        return Ok(None);
    };
    r.load(tree, size);
    r.draw_and_wait()?;
    // stage limit 診断中は描画が未完なので結果検証を skip する。
    // プロセスが生き残ったかどうかだけが判定材料になる。
    if std::env::var("CONTIXION_GPU_STAGE_LIMIT")
        .ok()
        .and_then(|v| v.trim().parse::<usize>().ok())
        .is_some_and(|limit| limit < 9)
    {
        return Ok(None);
    }
    assert_eq!(r.dropped_tile_entries()?, 0);
    Ok(Some(Scene {
        pixels: r.read_pixels()?,
        width: size[0] as usize,
    }))
}

fn assert_px(actual: [u8; 4], expected: [u8; 4], tolerance: u8) {
    for (a, e) in actual.into_iter().zip(expected) {
        assert!(
            a.abs_diff(e) <= tolerance,
            "actual {actual:?} expected {expected:?}"
        );
    }
}

fn base() -> TreeBuilder {
    TreeBuilder::new(LayoutNode::default(), Paint::solid(WHITE))
}

#[test]
fn fill_and_background() -> TestResult {
    let mut b = base();
    b.add(b.root(), boxed(10.0, 10.0, 20.0, 20.0), Paint::solid(RED))?;
    let Some(s) = render(&b.build()?, [64, 64])? else {
        return Ok(());
    };
    assert_px(s.px(20, 20), [255, 0, 0, 255], 1);
    assert_px(s.px(5, 5), [255, 255, 255, 255], 1);
    assert_px(s.px(40, 40), [255, 255, 255, 255], 1);
    assert_px(s.px(9, 20), [255, 255, 255, 255], 1);
    assert_px(s.px(10, 20), [255, 0, 0, 255], 1);
    Ok(())
}

#[test]
fn rounded_corner_is_transparent_and_edge_is_opaque() -> TestResult {
    let mut b = base();
    let paint = Paint {
        corner_radius: [10.0; 4],
        ..Paint::solid(RED)
    };
    b.add(b.root(), boxed(16.0, 16.0, 32.0, 32.0), paint)?;
    let Some(s) = render(&b.build()?, [64, 64])? else {
        return Ok(());
    };
    assert_px(s.px(16, 16), [255, 255, 255, 255], 1);
    assert_px(s.px(47, 47), [255, 255, 255, 255], 1);
    assert_px(s.px(32, 16), [255, 0, 0, 255], 1);
    assert_px(s.px(32, 32), [255, 0, 0, 255], 1);
    Ok(())
}

#[test]
fn horizontal_gradient_interpolates_end_to_end() -> TestResult {
    let mut b = base();
    let paint = Paint {
        fill_end: BLUE,
        ..Paint::solid(RED)
    };
    b.add(b.root(), boxed(0.0, 0.0, 64.0, 8.0), paint)?;
    let Some(s) = render(&b.build()?, [64, 64])? else {
        return Ok(());
    };
    let (left, mid, right) = (s.px(0, 4), s.px(32, 4), s.px(63, 4));
    assert!(left[0] > 245 && left[2] < 10, "{left:?}");
    assert!(right[2] > 245 && right[0] < 10, "{right:?}");
    assert!(
        mid[0].abs_diff(128) < 6 && mid[2].abs_diff(128) < 6,
        "{mid:?}"
    );
    Ok(())
}

#[test]
fn vertical_gradient_uses_angle() -> TestResult {
    let mut b = base();
    let paint = Paint {
        fill_end: BLUE,
        gradient_angle: std::f32::consts::FRAC_PI_2,
        ..Paint::solid(RED)
    };
    b.add(b.root(), boxed(0.0, 0.0, 8.0, 64.0), paint)?;
    let Some(s) = render(&b.build()?, [64, 64])? else {
        return Ok(());
    };
    assert!(s.px(4, 0)[0] > 245);
    assert!(s.px(4, 63)[2] > 245);
    assert!(s.px(0, 32)[0].abs_diff(s.px(7, 32)[0]) < 2);
    Ok(())
}

#[test]
fn hard_shadow_is_offset_and_below_fill() -> TestResult {
    let mut b = base();
    let paint = Paint {
        shadow_color: BLACK,
        shadow_offset: [8.0, 8.0],
        ..Paint::solid(RED)
    };
    b.add(b.root(), boxed(10.0, 10.0, 20.0, 20.0), paint)?;
    let Some(s) = render(&b.build()?, [64, 64])? else {
        return Ok(());
    };
    assert_px(s.px(35, 35), [0, 0, 0, 255], 1);
    assert_px(s.px(20, 20), [255, 0, 0, 255], 1);
    assert_px(s.px(9, 35), [255, 255, 255, 255], 1);
    assert_px(s.px(40, 40), [255, 255, 255, 255], 1);
    Ok(())
}

#[test]
fn blurred_shadow_decreases_with_distance() -> TestResult {
    let mut b = base();
    let paint = Paint {
        shadow_color: [0.0, 0.0, 0.0, 1.0],
        shadow_blur: 8.0,
        ..Paint::solid(RED)
    };
    b.add(b.root(), boxed(20.0, 20.0, 24.0, 24.0), paint)?;
    let Some(s) = render(&b.build()?, [64, 64])? else {
        return Ok(());
    };
    let at = |d: usize| s.px(43 + d, 32)[0];
    assert!(
        at(1) < at(3) && at(3) < at(6),
        "{} {} {}",
        at(1),
        at(3),
        at(6)
    );
    assert_eq!(s.px(43 + 9, 32)[0], 255);
    Ok(())
}

#[test]
fn clip_node_cuts_descendants() -> TestResult {
    let mut b = base();
    let clip = LayoutNode {
        kind: LayoutKind::Clip as u32,
        ..boxed(0.0, 0.0, 20.0, 20.0)
    };
    let c = b.add(b.root(), clip, Paint::solid(WHITE))?;
    b.add(c, boxed(0.0, 0.0, 40.0, 40.0), Paint::solid(GREEN))?;
    let Some(s) = render(&b.build()?, [64, 64])? else {
        return Ok(());
    };
    assert_px(s.px(10, 10), [0, 255, 0, 255], 1);
    assert_px(s.px(19, 19), [0, 255, 0, 255], 1);
    assert_px(s.px(20, 20), [255, 255, 255, 255], 1);
    assert_px(s.px(30, 30), [255, 255, 255, 255], 1);
    Ok(())
}

#[test]
fn later_sibling_and_child_paint_above() -> TestResult {
    let mut b = base();
    let first = b.add(b.root(), boxed(0.0, 0.0, 30.0, 30.0), Paint::solid(RED))?;
    b.add(first, boxed(10.0, 10.0, 30.0, 30.0), Paint::solid(GREEN))?;
    b.add(b.root(), boxed(20.0, 0.0, 30.0, 30.0), Paint::solid(BLUE))?;
    let Some(s) = render(&b.build()?, [64, 64])? else {
        return Ok(());
    };
    assert_px(s.px(5, 5), [255, 0, 0, 255], 1);
    assert_px(s.px(15, 15), [0, 255, 0, 255], 1);
    assert_px(s.px(25, 5), [0, 0, 255, 255], 1);
    assert_px(s.px(25, 15), [0, 0, 255, 255], 1);
    Ok(())
}

#[test]
fn border_draws_ring_between_outer_and_inner_rect() -> TestResult {
    let mut b = base();
    let node = LayoutNode {
        border: [2.0; 4],
        ..boxed(10.0, 10.0, 30.0, 30.0)
    };
    let paint = Paint {
        border_color: BLUE,
        ..Paint::solid(RED)
    };
    b.add(b.root(), node, paint)?;
    let Some(s) = render(&b.build()?, [64, 64])? else {
        return Ok(());
    };
    assert_px(s.px(10, 25), [0, 0, 255, 255], 1);
    assert_px(s.px(11, 25), [0, 0, 255, 255], 1);
    assert_px(s.px(12, 25), [255, 0, 0, 255], 1);
    assert_px(s.px(25, 25), [255, 0, 0, 255], 1);
    assert_px(s.px(38, 25), [0, 0, 255, 255], 1);
    Ok(())
}

#[test]
fn tile_boundary_spanning_rect_is_continuous() -> TestResult {
    let mut b = base();
    b.add(b.root(), boxed(10.0, 10.0, 100.0, 100.0), Paint::solid(RED))?;
    let Some(s) = render(&b.build()?, [130, 130])? else {
        return Ok(());
    };
    for x in 10..110 {
        assert_px(s.px(x, 60), [255, 0, 0, 255], 1);
    }
    assert_px(s.px(110, 60), [255, 255, 255, 255], 1);
    Ok(())
}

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
    let Some(mut r) = renderer() else {
        return Ok(());
    };
    let size = [1920, 1080];
    r.load(&tree, size);
    r.draw_and_wait()?;
    assert_eq!(r.dropped_tile_entries()?, 0);
    assert_layout_eq(&tree, &r.read_layout()?, [1920.0, 1080.0]);
    Ok(())
}

fn assert_layout_eq(tree: &Tree, gpu: &contixion_layout::Layout, viewport: [f32; 2]) {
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
        let Some(mut r) = renderer() else { return Ok(()) };
        let tree = build(&specs)?;
        r.load(&tree, <[u32; 2]>::from(view));
        r.draw_and_wait()?;
        assert_layout_eq(&tree, &r.read_layout()?, [exact(view.0), exact(view.1)]);
    }
}

#[test]
fn justify_variants_match_cpu() -> TestResult {
    let Some(mut r) = renderer() else {
        return Ok(());
    };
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
        r.load(&tree, [200, 50]);
        r.draw_and_wait()?;
        assert_layout_eq(&tree, &r.read_layout()?, [200.0, 50.0]);
    }
    Ok(())
}

#[test]
fn wide_stack_matches_cpu_for_shrink_and_grow() -> TestResult {
    let Some(mut r) = renderer() else {
        return Ok(());
    };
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
        r.load(&tree, [1920, 64]);
        r.draw_and_wait()?;
        assert_layout_eq(&tree, &r.read_layout()?, [1920.0, 64.0]);
    }
    Ok(())
}

#[test]
fn clip_scroll_matches_cpu() -> TestResult {
    let Some(mut r) = renderer() else {
        return Ok(());
    };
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
    r.load(&tree, [64, 64]);
    r.draw_and_wait()?;
    assert_layout_eq(&tree, &r.read_layout()?, [64.0, 64.0]);
    Ok(())
}

/// `shader.wgsl` の `Node` の 4 byte 語数が `LayoutNode` の大きさと一致する。GPU を使わない。
#[test]
fn shader_node_struct_matches_layout_node_size() {
    let body = include_str!("../src/shader.wgsl")
        .split("struct Node {")
        .nth(1)
        .and_then(|rest| rest.split('}').next())
        .unwrap_or_default();
    let words: usize = body
        .lines()
        .filter_map(|line| line.split_once(':'))
        .map(|(_, ty)| ty.trim().trim_end_matches(','))
        .map(|ty| {
            ty.strip_prefix("array<")
                .and_then(|inner| inner.strip_suffix('>'))
                .and_then(|inner| inner.split_once(','))
                .map_or(1, |(_, count)| count.trim().parse().unwrap_or(0))
        })
        .sum();
    assert_eq!(words * 4, std::mem::size_of::<LayoutNode>());
}

/// Windows WARP AV の切り分け用: contixion の資源を使わない最小 compute。
/// 空 dispatch が落ちるなら wgpu/WARP 側、barrier 版だけ落ちるなら
/// workgroup barrier、sparse 版だけ落ちるなら bind group 形状が引き金。
fn diag_raw(name: &str, wgsl: &str, entries: &[(u32, wgpu::BindingResource<'_>)]) {
    diag_raw_entry(name, wgsl, "main", entries);
}

fn diag_raw_entry(
    name: &str,
    wgsl: &str,
    entry: &str,
    entries: &[(u32, wgpu::BindingResource<'_>)],
) {
    let Some(g) = gpu() else {
        return;
    };
    eprintln!("[diag-raw] {name}: creating pipeline");
    let module = g.device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some(name),
        source: wgpu::ShaderSource::Wgsl(wgsl.into()),
    });
    let pipeline = g
        .device
        .create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some(name),
            layout: None,
            module: &module,
            entry_point: Some(entry),
            compilation_options: wgpu::PipelineCompilationOptions::default(),
            cache: None,
        });
    let group = g.device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some(name),
        layout: &pipeline.get_bind_group_layout(0),
        entries: &entries
            .iter()
            .map(|(binding, resource)| wgpu::BindGroupEntry {
                binding: *binding,
                resource: resource.clone(),
            })
            .collect::<Vec<_>>(),
    });
    let mut encoder = g
        .device
        .create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
    {
        let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor::default());
        pass.set_pipeline(&pipeline);
        pass.set_bind_group(0, &group, &[]);
        pass.dispatch_workgroups(1, 1, 1);
    }
    eprintln!("[diag-raw] {name}: submitting");
    g.queue.submit([encoder.finish()]);
    eprintln!("[diag-raw] {name}: waiting");
    let _ = g.device.poll(wgpu::PollType::wait_indefinitely());
    eprintln!("[diag-raw] {name}: done");
}

fn diag_storage(g: &Gpu, bytes: u64) -> wgpu::Buffer {
    g.device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("diag"),
        size: bytes,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

#[test]
fn diag_raw_empty64() {
    diag_raw(
        "empty64",
        "@compute @workgroup_size(64) fn main(@builtin(local_invocation_index) t: u32) {}",
        &[],
    );
}

#[test]
fn diag_raw_barrier_reduce() {
    let Some(g) = gpu() else {
        return;
    };
    let out = diag_storage(g, 256);
    diag_raw(
        "barrier_reduce",
        r"
var<workgroup> lane_values: array<f32, 64>;
@group(0) @binding(0) var<storage, read_write> out: array<f32>;
@compute @workgroup_size(64)
fn main(@builtin(local_invocation_index) t: u32) {
    lane_values[t] = f32(t);
    workgroupBarrier();
    for (var s = 32u; s > 0u; s = s >> 1u) {
        if (t < s) {
            lane_values[t] = max(lane_values[t], lane_values[t + s]);
        }
        workgroupBarrier();
    }
    if (t == 0u) {
        out[0] = lane_values[0];
    }
}
",
        &[(0, out.as_entire_binding())],
    );
}

const DIAG_SPARSE_WGSL: &str = r"
struct Frame {
    view_w: f32,
    view_h: f32,
    node_count: u32,
    tiles_x: u32,
    tiles_y: u32,
    list_capacity: u32,
    level_start: u32,
    level_count: u32,
    cmd_count: u32,
    glyph_count: u32,
}
struct Node {
    parent: u32,
    child_start: u32,
    child_count: u32,
    kind: u32,
    size: array<f32, 2>,
    size_min: array<f32, 2>,
    size_max: array<f32, 2>,
    padding: array<f32, 4>,
    margin: array<f32, 4>,
    border: array<f32, 4>,
    gap: f32,
    axis: u32,
    align_items: u32,
    justify_content: u32,
    grow: f32,
    shrink: f32,
    basis: f32,
    scroll: array<f32, 2>,
}
@group(0) @binding(0) var<uniform> frame: Frame;
@group(0) @binding(1) var<storage, read> nodes: array<Node>;
@group(0) @binding(3) var<storage, read> order: array<u32>;
@group(0) @binding(4) var<storage, read_write> natural: array<vec2<f32>>;
@group(0) @binding(13) var<storage, read> children: array<u32>;
@compute @workgroup_size(64)
fn main(@builtin(local_invocation_index) t: u32) {
    if (t == 0u) {
        let i = order[frame.level_start];
        natural[i] = vec2<f32>(nodes[i].size[0] + f32(children[0]), frame.view_w);
    }
}
";

/// measure と同じ bind 形状: uniform (256 間隔の 2 番目) + 疎な binding 番号
/// (0, 1, 3, 4, 13) + 124 byte 構造体配列の読み書き。
#[test]
fn diag_raw_sparse_measure_shape() {
    let Some(g) = gpu() else {
        return;
    };
    let frames = g.device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("diag-frames"),
        size: 768,
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let nodes = diag_storage(g, 248);
    let order = diag_storage(g, 8);
    let natural = diag_storage(g, 16);
    let children = diag_storage(g, 8);
    let frame_binding = wgpu::BindingResource::Buffer(wgpu::BufferBinding {
        buffer: &frames,
        offset: 512,
        size: std::num::NonZeroU64::new(40),
    });
    diag_raw(
        "sparse_measure_shape",
        DIAG_SPARSE_WGSL,
        &[
            (0, frame_binding),
            (1, nodes.as_entire_binding()),
            (3, order.as_entire_binding()),
            (13, children.as_entire_binding()),
            (4, natural.as_entire_binding()),
        ],
    );
}

/// measure 形状のバッファへ何を書くか。実データは blurred_shadow の
/// 最深レベル (level_start=1, order=[0,1], 子 1 個の root + 24x24 の子)。
#[derive(Clone, Copy)]
enum DiagData {
    /// 全バッファ 0 初期化のまま。
    Zero,
    /// frame (level_count=1) だけ write_buffer。
    FrameOnly,
    /// frame / nodes / order / children 全部 write_buffer。
    All,
    /// frames を buffer_init (UNIFORM のみ、実 Renderer と同じ) で作る。
    InitFrames,
}

fn diag_words_bytes(words: &[u32]) -> Vec<u8> {
    words.iter().flat_map(|w| w.to_le_bytes()).collect()
}

fn diag_frame_words(level_start: u32) -> [u32; 10] {
    [
        64.0f32.to_bits(),
        64.0f32.to_bits(),
        2,
        4,
        4,
        1 << 20,
        level_start,
        1,
        2,
        0,
    ]
}

fn diag_node_words() -> Vec<u32> {
    // Node は 31 word (124B)。フィールド順は shader.wgsl の struct Node。
    let auto = AUTO.to_bits();
    let max = f32::MAX.to_bits();
    let node = |parent: u32, child_start: u32, child_count: u32, size: f32, margin: f32| {
        [
            parent,           // parent
            child_start,      // child_start
            child_count,      // child_count
            0,                // kind (Box)
            size.to_bits(),   // size[0]
            size.to_bits(),   // size[1]
            0,                // size_min[0]
            0,                // size_min[1]
            max,              // size_max[0]
            max,              // size_max[1]
            0,                // padding[0]
            0,                // padding[1]
            0,                // padding[2]
            0,                // padding[3]
            margin.to_bits(), // margin[0]
            margin.to_bits(), // margin[1]
            0,                // margin[2]
            0,                // margin[3]
            0,                // border[0]
            0,                // border[1]
            0,                // border[2]
            0,                // border[3]
            0,                // gap
            0,                // axis
            0,                // align_items
            0,                // justify_content
            0,                // grow
            1.0f32.to_bits(), // shrink
            auto,             // basis
            0,                // scroll[0]
            0,                // scroll[1]
        ]
    };
    let root = node(u32::MAX, 0, 1, AUTO, 0.0);
    [root, node(0, 1, 0, 24.0, 20.0)].concat()
}

/// measure と同じ寸法・bind 形状で 1 workgroup dispatch する。
/// `all_pipelines` では実 shader の全 pipeline を先に作って保持する。
fn diag_measure_shape(name: &str, wgsl: &str, entry: &str, data: DiagData, all_pipelines: bool) {
    let Some(g) = gpu() else {
        return;
    };
    let _pipelines: Vec<wgpu::ComputePipeline> = if all_pipelines {
        let module = g.device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("diag-all-pipelines"),
            source: wgpu::ShaderSource::Wgsl(include_str!("../src/shader.wgsl").into()),
        });
        [
            "measure",
            "place",
            "clip_pass",
            "emit",
            "emit_glyph",
            "bin_count",
            "scan",
            "bin_fill",
            "bin_sort",
            "raster",
        ]
        .iter()
        .map(|entry| {
            g.device
                .create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
                    label: Some(entry),
                    layout: None,
                    module: &module,
                    entry_point: Some(entry),
                    compilation_options: wgpu::PipelineCompilationOptions::default(),
                    cache: None,
                })
        })
        .collect()
    } else {
        Vec::new()
    };
    let frames = match data {
        DiagData::InitFrames => {
            use wgpu::util::DeviceExt as _;
            let mut bytes = vec![0u8; 768];
            bytes[512..552].copy_from_slice(&diag_words_bytes(&diag_frame_words(1)));
            g.device
                .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some("diag-frames"),
                    contents: &bytes,
                    usage: wgpu::BufferUsages::UNIFORM,
                })
        }
        _ => g.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("diag-frames"),
            size: 768,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        }),
    };
    let nodes = diag_storage(g, 248);
    let order = diag_storage(g, 8);
    let natural = diag_storage(g, 16);
    let children = diag_storage(g, 8);
    match data {
        DiagData::Zero | DiagData::InitFrames => {}
        DiagData::FrameOnly => {
            let mut words = [0u32; 10];
            words[7] = 1;
            g.queue
                .write_buffer(&frames, 512, &diag_words_bytes(&words));
        }
        DiagData::All => {
            g.queue
                .write_buffer(&frames, 512, &diag_words_bytes(&diag_frame_words(1)));
            g.queue
                .write_buffer(&nodes, 0, &diag_words_bytes(&diag_node_words()));
            g.queue.write_buffer(&order, 0, &diag_words_bytes(&[0, 1]));
            g.queue
                .write_buffer(&children, 0, &diag_words_bytes(&[1, 0]));
        }
    }
    let frame_binding = wgpu::BindingResource::Buffer(wgpu::BufferBinding {
        buffer: &frames,
        offset: 512,
        size: std::num::NonZeroU64::new(40),
    });
    diag_raw_entry(
        name,
        wgsl,
        entry,
        &[
            (0, frame_binding),
            (1, nodes.as_entire_binding()),
            (3, order.as_entire_binding()),
            (13, children.as_entire_binding()),
            (4, natural.as_entire_binding()),
        ],
    );
}

/// 実 shader.wgsl の measure 本体、データは 0 (level_count=1 のみ)。
/// 落ちるなら実モジュール/本体、通るなら実データか Renderer 文脈。
#[test]
fn diag_raw_real_module_measure_zero() {
    diag_measure_shape(
        "real_module_measure_zero",
        include_str!("../src/shader.wgsl"),
        "measure",
        DiagData::FrameOnly,
        false,
    );
}

/// 実 shader.wgsl の measure 本体 + blurred_shadow 最深レベルの実データ。
/// Renderer 文脈 (他 pipeline / 資源 / clear) なしで再現するか。
#[test]
fn diag_raw_real_module_measure_data() {
    diag_measure_shape(
        "real_module_measure_data",
        include_str!("../src/shader.wgsl"),
        "measure",
        DiagData::All,
        false,
    );
}

/// 実 shader.wgsl の realclone (sink 付きコピー)、データ 0。raw 文脈で entry 差だけ分離。
#[test]
fn diag_raw_realclone_zero() {
    diag_measure_shape(
        "realclone_zero",
        include_str!("../src/shader.wgsl"),
        "measure_diag_realclone",
        DiagData::FrameOnly,
        false,
    );
}

/// 実 shader.wgsl の realclone + 実データ。
#[test]
fn diag_raw_realclone_data() {
    diag_measure_shape(
        "realclone_data",
        include_str!("../src/shader.wgsl"),
        "measure_diag_realclone",
        DiagData::All,
        false,
    );
}

/// 実 shader.wgsl の nosink (sink なしコピー)、データ 0。AV なら sink が回避要因。
#[test]
fn diag_raw_nosink_zero() {
    diag_measure_shape(
        "nosink_zero",
        include_str!("../src/shader.wgsl"),
        "measure_diag_nosink",
        DiagData::FrameOnly,
        false,
    );
}

/// 実 shader.wgsl の nosink + 実データ。
#[test]
fn diag_raw_nosink_data() {
    diag_measure_shape(
        "nosink_data",
        include_str!("../src/shader.wgsl"),
        "measure_diag_nosink",
        DiagData::All,
        false,
    );
}

/// sparse 本体 + 実データの write_buffer 先行。
/// write_buffer の staging が引き金なら落ちる。
#[test]
fn diag_raw_sparse_writebuffer() {
    diag_measure_shape(
        "sparse_writebuffer",
        DIAG_SPARSE_WGSL,
        "main",
        DiagData::All,
        false,
    );
}

/// sparse 本体 + frames だけ実 Renderer と同じ buffer_init / UNIFORM のみ。
#[test]
fn diag_raw_sparse_init_frames() {
    diag_measure_shape(
        "sparse_init_frames",
        DIAG_SPARSE_WGSL,
        "main",
        DiagData::InitFrames,
        false,
    );
}

/// 実 shader の全 pipeline を作った後で sparse dispatch。
/// 他 pipeline の生成が WARP 状態を壊すなら落ちる。
#[test]
fn diag_raw_all_pipelines_sparse() {
    diag_measure_shape(
        "all_pipelines_sparse",
        DIAG_SPARSE_WGSL,
        "main",
        DiagData::Zero,
        true,
    );
}
