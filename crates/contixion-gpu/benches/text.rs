//! P2 測定: 日本語・英語・アラビア語混在 1,000 行。3840x2160、12 px、列優先の密配置。
//! 項目: `text/shape_1000_lines` (CPU, キャッシュなし), `text/shape_1000_lines_keep` (CPU, キャッシュなし, 結果と `Shaper` の破棄を計測外へ), `text/shape_1000_lines_cached` (CPU, 全行がキャッシュ済み),
//! `text/scene_build` (CPU, シェーピング + ラスタライズ込み), frame/draw,
//! `frame/load_and_draw` (グリフ・アトラス不変), `frame/load_and_draw_new_scene` (毎回グリフ命令とアトラスを書き込み),
//! `frame/pack_glyphs` (CPU, 28 B グリフ配列・配置表・クリップ表の生成のみ)。
//! 環境変数 `CONTIXION_BENCH_EVICT=1` のとき、行キャッシュの世代入れ替え (4,096 行の破棄) と `Shaper` 破棄の所要時間を標準エラー出力へ出す。

use std::error::Error;
use std::hint::black_box;
use std::time::{Duration, Instant};

use contixion_fixtures::{dense_scene, mixed_lines};
use contixion_gpu::{Gpu, Renderer, pack_glyphs};
use contixion_layout::{LayoutNode, Paint, TreeBuilder};
use contixion_text::{FontSystem, Shaper, TextStyle};
use criterion::{Criterion, criterion_group, criterion_main};

const LINES: usize = 1000;
const VIEW: [u32; 2] = [3840, 2160];

/// 値は i16 の範囲内 (ベンチのビューポート寸法)。
fn exact<T: TryInto<i16>>(value: T) -> f32 {
    value.try_into().map_or(f32::NAN, f32::from)
}

fn report(name: &str, samples: &mut [f64]) {
    samples.sort_by(f64::total_cmp);
    let (Some(min), Some(median), Some(max)) = (
        samples.first(),
        samples.get(samples.len() / 2),
        samples.last(),
    ) else {
        return;
    };
    eprintln!("{name}: min {min:.3} ms, median {median:.3} ms, max {max:.3} ms");
}

fn bench(c: &mut Criterion) {
    if let Err(error) = run(c) {
        eprintln!("bench: {error}");
    }
}

fn run(c: &mut Criterion) -> Result<(), Box<dyn Error>> {
    let gpu = Gpu::request()?;
    eprintln!("adapter: {:?}", gpu.adapter_info);
    let mut fonts = FontSystem::system()?;
    let style = TextStyle {
        size: 12.0,
        ..TextStyle::default()
    };
    let texts = mixed_lines(LINES);
    c.bench_function("text/shape_1000_lines", |b| {
        b.iter(|| {
            let mut shaper = Shaper::new();
            texts
                .iter()
                .try_for_each(|t| shaper.shape(&mut fonts, t, &style).map(|_| ()))
        });
    });
    c.bench_function("text/shape_1000_lines_keep", |b| {
        b.iter(|| {
            let mut shaper = Shaper::new();
            let lines = texts
                .iter()
                .map(|t| shaper.shape(&mut fonts, t, &style))
                .collect::<Result<Vec<_>, _>>();
            (shaper, lines)
        });
    });
    if std::env::var_os("CONTIXION_BENCH_EVICT").is_some() {
        let unique: Vec<String> = (0..8193).map(|i| format!("行{i}")).collect();
        let (last, warm) = unique.split_last().ok_or("empty eviction set")?;
        let (mut evict, mut dropped) = (Vec::new(), Vec::new());
        for _ in 0..20 {
            let mut shaper = Shaper::new();
            for t in warm {
                shaper.shape(&mut fonts, t, &style)?;
            }
            let start = Instant::now();
            shaper.shape(&mut fonts, last, &style)?;
            evict.push(start.elapsed().as_secs_f64() * 1e3);
            let start = Instant::now();
            drop(shaper);
            dropped.push(start.elapsed().as_secs_f64() * 1e3);
        }
        report("shape with eviction of 4096 lines", &mut evict);
        report("drop shaper holding 8192 lines", &mut dropped);
    }
    let mut cached = Shaper::new();
    for t in &texts {
        cached.shape(&mut fonts, t, &style)?;
    }
    c.bench_function("text/shape_1000_lines_cached", |b| {
        b.iter(|| {
            texts
                .iter()
                .try_for_each(|t| cached.shape(&mut fonts, t, &style).map(|_| ()))
        });
    });
    let view = [exact(VIEW[0]), exact(VIEW[1])];
    let root = LayoutNode {
        size: view,
        ..LayoutNode::default()
    };
    let tree = TreeBuilder::new(root, Paint::solid([1.0; 4])).build()?;
    let mut r = Renderer::new(gpu.device.clone(), gpu.queue)?;
    let scene = dense_scene(&mut fonts, LINES, view, &style)?;
    eprintln!("glyphs {}", scene.glyphs().len());
    c.bench_function("text/scene_build", |b| {
        b.iter(|| dense_scene(&mut fonts, LINES, view, &style));
    });
    r.load_with_text(&tree, VIEW, Some(&scene))?;
    c.bench_function("frame/draw", |b| b.iter(|| r.draw_and_wait()));
    c.bench_function("frame/load_and_draw", |b| {
        b.iter(|| {
            r.load_with_text(&tree, VIEW, Some(&scene))
                .and_then(|()| r.draw_and_wait())
        });
    });
    let other = dense_scene(&mut fonts, LINES, view, &style)?;
    c.bench_function("frame/load_and_draw_new_scene", |b| {
        let mut flip = false;
        b.iter(|| {
            flip = !flip;
            r.load_with_text(&tree, VIEW, Some(if flip { &other } else { &scene }))
                .and_then(|()| r.draw_and_wait())
        });
    });
    c.bench_function("frame/pack_glyphs", |b| {
        b.iter(|| pack_glyphs(1, black_box(scene.glyphs())));
    });
    assert_eq!(r.dropped_tile_entries()?, 0);
    Ok(())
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
