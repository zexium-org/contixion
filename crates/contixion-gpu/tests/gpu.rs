//! GPU 出力の検証。アダプタがない環境では `CONTIXION_REQUIRE_GPU=1` のとき失敗、未設定のとき skip。

use std::sync::OnceLock;

use contixion_gpu::{Gpu, Renderer, RendererError};
use contixion_layout::{
    AUTO, Align, Axis, FillSource, Justify, LayoutKind, LayoutNode, NodeId, Paint, Tree,
    TreeBuilder, TreeError, compute,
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
    GPU.get_or_init(|| match Gpu::request() {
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
    // アダプタが無い場合は skip するが、パイプライン作成の失敗はテスト失敗。
    gpu().map(|g| Renderer::new(g.device.clone(), g.queue.clone()).expect("Renderer::new"))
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
    r.load(tree, size)?;
    r.draw_and_wait()?;
    assert_eq!(r.dropped_tile_entries()?, 0);
    let pixels = r.read_pixels()?;
    // 診断: 全ゼロ読み戻し・部分欠落を CI ログで判別できるよう統計を出す。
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
    Ok(Some(scene))
}

/// 診断: 最小シーンを段ごとの prefix で実行し、各段後のバッファ値を出す。
/// どの段で値が壊れるか (measure/place/clip/emit/bin/raster/readback) を
/// CI ログ 1 本で特定するためのもの。通常の検証も兼ねる。
#[test]
fn diag_stage_by_stage_first_frame() -> TestResult {
    let Some(mut r) = renderer() else {
        return Ok(());
    };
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
