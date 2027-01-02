//! GPU output tests. Without an adapter they skip, or fail if `CONTIXION_REQUIRE_GPU=1`.

use contixion_gpu::{Gpu, Renderer, RendererError};
use contixion_layout::{
    AUTO, Align, Axis, FillSource, Justify, LayoutKind, LayoutNode, NodeId, Paint, Tree,
    TreeBuilder, TreeError, compute,
};
use proptest::prelude::*;
use proptest::test_runner::FileFailurePersistence;

type TestResult = Result<(), Box<dyn std::error::Error>>;

fn exact<T: TryInto<i16>>(value: T) -> f32 {
    value.try_into().map_or(f32::NAN, f32::from)
}

/// Runs `f` inside `Gpu::with`; `None` (skip) without an adapter, unless
/// `CONTIXION_REQUIRE_GPU=1`. Pipeline creation failures panic, as before.
fn with_gpu<R>(f: impl for<'d> FnOnce(Gpu<'d>) -> R) -> Option<R> {
    match Gpu::with(|gpu| {
        eprintln!("adapter: {:?}", gpu.adapter_info);
        f(gpu)
    }) {
        Ok(result) => Some(result),
        Err(e) => {
            assert!(
                std::env::var_os("CONTIXION_REQUIRE_GPU").is_none(),
                "no GPU: {e}"
            );
            eprintln!("skip: no GPU: {e}");
            None
        }
    }
}

fn with_renderer<R>(f: impl for<'d> FnOnce(Renderer<'d>) -> R) -> Option<R> {
    with_gpu(|gpu| f(Renderer::new(gpu.device, gpu.queue).expect("Renderer::new")))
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
    with_renderer(|mut r| -> Result<Scene, RendererError> {
        r.load(tree, size)?;
        r.draw_and_wait()?;
        assert_eq!(r.dropped_tile_entries()?, 0);
        let pixels = r.read_pixels()?;
        let nonzero = pixels.iter().filter(|&&b| b != 0).count();
        let scene = Scene {
            pixels,
            width: size[0] as usize,
        };
        eprintln!(
            "render {size:?}: nonzero_bytes={nonzero}/{} px(0,0)={:?} px(center)={:?}",
            scene.pixels.len(),
            scene.px(0, 0),
            scene.px((size[0] / 2) as usize, (size[1] / 2) as usize),
        );
        Ok(scene)
    })
    .transpose()
}

/// Diagnostics: dumps buffers after each stage to locate from a CI log where values break.
#[test]
fn diag_stage_by_stage_first_frame() -> TestResult {
    let Some(result) = with_renderer(|mut r| -> TestResult {
        let mut b = base();
        b.add(b.root(), boxed(10.0, 10.0, 20.0, 20.0), Paint::solid(RED))?;
        let tree = b.build()?;
        r.load(&tree, [64, 64])?;
        for (n, stage) in contixion_gpu::STAGES.iter().enumerate() {
            r.draw_prefix_and_wait(n + 1)?;
            eprintln!("diag after {stage}: {}", r.diag_snapshot()?);
        }
        let pixels = r.read_pixels()?;
        let scene = Scene { pixels, width: 64 };
        let nonzero = scene.pixels.iter().filter(|&&b| b != 0).count();
        eprintln!(
            "diag pixels: nonzero_bytes={nonzero}/{} px(20,20)={:?} px(5,5)={:?}",
            scene.pixels.len(),
            scene.px(20, 20),
            scene.px(5, 5),
        );
        assert_px(scene.px(20, 20), [255, 0, 0, 255], 1);
        assert_px(scene.px(5, 5), [255, 255, 255, 255], 1);
        Ok(())
    }) else {
        return Ok(());
    };
    result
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

#[path = "gpu/layout.rs"]
mod layout;
#[path = "gpu/paint.rs"]
mod paint;
