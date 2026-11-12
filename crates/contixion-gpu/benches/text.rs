//! P2 測定: 日本語・英語・アラビア語混在 1,000 行。3840x2160、12 px、列優先の密配置。
//! 項目: text/shape_1000_lines (CPU, キャッシュなし), text/shape_1000_lines_cached (CPU, 全行がキャッシュ済み),
//! text/scene_build (CPU, シェーピング + ラスタライズ込み), frame/draw,
//! frame/load_and_draw (グリフ・アトラス不変), frame/load_and_draw_new_scene (毎回グリフ命令とアトラスを書き込み),
//! frame/interleave (CPU, グリフ命令配列の生成のみ)。

use std::hint::black_box;
use std::time::Duration;

use contixion_gpu::{Gpu, Renderer, interleave};
use contixion_layout::{LayoutNode, Paint, TreeBuilder};
use contixion_text::{FontSystem, Shaper, TextStyle, sample};
use criterion::{Criterion, criterion_group, criterion_main};

const LINES: usize = 1000;
const VIEW: [u32; 2] = [3840, 2160];

fn bench(c: &mut Criterion) {
    let gpu = pollster::block_on(Gpu::request()).expect("no GPU adapter");
    eprintln!("adapter: {:?}", gpu.adapter_info);
    let mut fonts = FontSystem::system().expect("system fonts");
    let style = TextStyle {
        size: 12.0,
        ..TextStyle::default()
    };
    let texts = sample::mixed_lines(LINES);
    c.bench_function("text/shape_1000_lines", |b| {
        b.iter(|| {
            let mut shaper = Shaper::new();
            for t in &texts {
                shaper.shape(&mut fonts, t, &style).unwrap();
            }
        })
    });
    c.bench_function("text/shape_1000_lines_cached", |b| {
        let mut shaper = Shaper::new();
        for t in &texts {
            shaper.shape(&mut fonts, t, &style).unwrap();
        }
        b.iter(|| {
            for t in &texts {
                shaper.shape(&mut fonts, t, &style).unwrap();
            }
        })
    });
    let view = [VIEW[0] as f32, VIEW[1] as f32];
    let root = LayoutNode {
        size: view,
        ..LayoutNode::default()
    };
    let tree = TreeBuilder::new(root, Paint::solid([1.0; 4]))
        .build()
        .unwrap();
    let mut r = Renderer::new(gpu.device.clone(), gpu.queue.clone());
    let scene = sample::dense_scene(&mut fonts, LINES, view, &style);
    eprintln!("glyphs {}", scene.glyphs().len());
    c.bench_function("text/scene_build", |b| {
        b.iter(|| sample::dense_scene(&mut fonts, LINES, view, &style))
    });
    r.load_with_text(&tree, VIEW, Some(&scene));
    c.bench_function("frame/draw", |b| b.iter(|| r.draw_and_wait()));
    c.bench_function("frame/load_and_draw", |b| {
        b.iter(|| {
            r.load_with_text(&tree, VIEW, Some(&scene));
            r.draw_and_wait();
        })
    });
    let other = sample::dense_scene(&mut fonts, LINES, view, &style);
    c.bench_function("frame/load_and_draw_new_scene", |b| {
        let mut flip = false;
        b.iter(|| {
            flip = !flip;
            r.load_with_text(&tree, VIEW, Some(if flip { &other } else { &scene }));
            r.draw_and_wait();
        })
    });
    c.bench_function("frame/interleave", |b| {
        b.iter(|| interleave(1, black_box(scene.glyphs())))
    });
    assert_eq!(r.dropped_tile_entries(), 0);
}

criterion_group! {
    name = benches;
    config = Criterion::default()
        .sample_size(10)
        .warm_up_time(Duration::from_secs(1))
        .measurement_time(Duration::from_secs(5));
    targets = bench
}
criterion_main!(benches);
