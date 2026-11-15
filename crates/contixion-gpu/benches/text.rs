//! P2 測定: 日本語・英語・アラビア語混在 1,000 行。3840x2160、12 px、列優先の密配置。
//! 項目: `text/shape_1000_lines` (CPU, キャッシュなし), `text/shape_1000_lines_keep` (CPU, キャッシュなし, 結果と `Shaper` の破棄を計測外へ), `text/shape_1000_lines_cached` (CPU, 全行がキャッシュ済み),
//! `text/scene_build` (CPU, シェーピング + ラスタライズ込み), frame/draw,
//! `frame/load_and_draw` (グリフ・アトラス不変), `frame/load_and_draw_new_scene` (毎回グリフ命令とアトラスを書き込み),
//! frame/interleave (CPU, グリフ命令配列の生成のみ)。
//! 環境変数 `CONTIXION_BENCH_EVICT=1` のとき、行キャッシュの世代入れ替え (4,096 行の破棄) と `Shaper` 破棄の所要時間を標準エラー出力へ出す。

use std::hint::black_box;
use std::time::{Duration, Instant};

use contixion_fixtures::{dense_scene, mixed_lines};
use contixion_gpu::{Gpu, Renderer, interleave};
use contixion_layout::{LayoutNode, Paint, TreeBuilder};
use contixion_text::{FontSystem, Shaper, TextStyle};
use criterion::{Criterion, criterion_group, criterion_main};

const LINES: usize = 1000;
const VIEW: [u32; 2] = [3840, 2160];

/// 値は i16 の範囲内 (ベンチのビューポート寸法)。
fn exact<T: TryInto<i16>>(value: T) -> f32 {
    f32::from(value.try_into().unwrap_or_else(|_| panic!("i16 の範囲外")))
}

fn report(name: &str, samples: &mut [f64]) {
    samples.sort_by(f64::total_cmp);
    eprintln!(
        "{name}: min {:.3} ms, median {:.3} ms, max {:.3} ms",
        samples[0],
        samples[samples.len() / 2],
        samples[samples.len() - 1]
    );
}

fn bench(c: &mut Criterion) {
    let gpu = pollster::block_on(Gpu::request()).expect("no GPU adapter");
    eprintln!("adapter: {:?}", gpu.adapter_info);
    let mut fonts = FontSystem::system().expect("system fonts");
    let style = TextStyle {
        size: 12.0,
        ..TextStyle::default()
    };
    let texts = mixed_lines(LINES);
    c.bench_function("text/shape_1000_lines", |b| {
        b.iter(|| {
            let mut shaper = Shaper::new();
            for t in &texts {
                shaper.shape(&mut fonts, t, &style).unwrap();
            }
        });
    });
    c.bench_function("text/shape_1000_lines_keep", |b| {
        b.iter(|| {
            let mut shaper = Shaper::new();
            let lines: Vec<_> = texts
                .iter()
                .map(|t| shaper.shape(&mut fonts, t, &style).unwrap())
                .collect();
            (shaper, lines)
        });
    });
    if std::env::var_os("CONTIXION_BENCH_EVICT").is_some() {
        let unique: Vec<String> = (0..8193).map(|i| format!("行{i}")).collect();
        let (mut evict, mut dropped) = (Vec::new(), Vec::new());
        for _ in 0..20 {
            let mut shaper = Shaper::new();
            for t in &unique[..8192] {
                shaper.shape(&mut fonts, t, &style).unwrap();
            }
            let start = Instant::now();
            shaper.shape(&mut fonts, &unique[8192], &style).unwrap();
            evict.push(start.elapsed().as_secs_f64() * 1e3);
            let start = Instant::now();
            drop(shaper);
            dropped.push(start.elapsed().as_secs_f64() * 1e3);
        }
        report("shape with eviction of 4096 lines", &mut evict);
        report("drop shaper holding 8192 lines", &mut dropped);
    }
    c.bench_function("text/shape_1000_lines_cached", |b| {
        let mut shaper = Shaper::new();
        for t in &texts {
            shaper.shape(&mut fonts, t, &style).unwrap();
        }
        b.iter(|| {
            for t in &texts {
                shaper.shape(&mut fonts, t, &style).unwrap();
            }
        });
    });
    let view = [exact(VIEW[0]), exact(VIEW[1])];
    let root = LayoutNode {
        size: view,
        ..LayoutNode::default()
    };
    let tree = TreeBuilder::new(root, Paint::solid([1.0; 4]))
        .build()
        .unwrap();
    let mut r = Renderer::new(gpu.device.clone(), gpu.queue);
    let scene = dense_scene(&mut fonts, LINES, view, &style);
    eprintln!("glyphs {}", scene.glyphs().len());
    c.bench_function("text/scene_build", |b| {
        b.iter(|| dense_scene(&mut fonts, LINES, view, &style));
    });
    r.load_with_text(&tree, VIEW, Some(&scene));
    c.bench_function("frame/draw", |b| b.iter(|| r.draw_and_wait()));
    c.bench_function("frame/load_and_draw", |b| {
        b.iter(|| {
            r.load_with_text(&tree, VIEW, Some(&scene));
            r.draw_and_wait();
        });
    });
    let other = dense_scene(&mut fonts, LINES, view, &style);
    c.bench_function("frame/load_and_draw_new_scene", |b| {
        let mut flip = false;
        b.iter(|| {
            flip = !flip;
            r.load_with_text(&tree, VIEW, Some(if flip { &other } else { &scene }));
            r.draw_and_wait();
        });
    });
    c.bench_function("frame/interleave", |b| {
        b.iter(|| interleave(1, black_box(scene.glyphs())));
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
