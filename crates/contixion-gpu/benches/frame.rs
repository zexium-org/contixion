//! One-frame time for 10,000 rects at 1920x1080 (layout + clip + emit + raster, buffers uploaded).

use contixion_gpu::{Gpu, Renderer, STAGES};
use contixion_layout::{
    AUTO, Align, Axis, LayoutKind, LayoutNode, Paint, Tree, TreeBuilder, TreeError,
};
use criterion::{Criterion, criterion_group, criterion_main};
use std::error::Error;
use std::time::Instant;

fn clip_paint(t: usize) -> Paint {
    Paint {
        corner_radius: [2.0; 4],
        shadow_color: [0.0, 0.0, 0.0, 0.3],
        shadow_blur: 1.5,
        fill_end: [0.2, 0.4, 0.9, 1.0],
        ..Paint::solid([0.9, exact(t % 7).mul_add(0.1, 0.3), 0.2, 1.0])
    }
}

fn exact<T: TryInto<i16>>(value: T) -> f32 {
    value.try_into().map_or(f32::NAN, f32::from)
}

fn timeline(tracks: usize, clips: usize) -> Result<Tree, TreeError> {
    let root = LayoutNode {
        kind: LayoutKind::Stack as u32,
        axis: Axis::Column as u32,
        align: Align::Stretch as u32,
        ..LayoutNode::default()
    };
    let mut b = TreeBuilder::new(root, Paint::solid([1.0; 4]));
    let track = LayoutNode {
        kind: LayoutKind::Stack as u32,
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
            b.add(tr, node, clip_paint(t))?;
        }
    }
    b.build()
}

fn flat(count: usize) -> Result<Tree, TreeError> {
    let root = LayoutNode {
        kind: LayoutKind::Stack as u32,
        ..LayoutNode::default()
    };
    let mut b = TreeBuilder::new(root, Paint::solid([1.0; 4]));
    for c in 0..count {
        let node = LayoutNode {
            size: [6.0, 7.0],
            margin: [0.0, 0.0, 1.0, 0.0],
            ..LayoutNode::default()
        };
        b.add(b.root(), node, clip_paint(c))?;
    }
    b.build()
}

fn bench(c: &mut Criterion) {
    if let Err(error) = run(c) {
        eprintln!("bench: {error}");
    }
}

fn run(c: &mut Criterion) -> Result<(), Box<dyn Error>> {
    Gpu::with(|gpu| run_with(c, gpu))?
}

fn run_with(c: &mut Criterion, gpu: Gpu<'_>) -> Result<(), Box<dyn Error>> {
    eprintln!("adapter: {:?}", gpu.adapter_info);
    let mut r = Renderer::new(gpu.device.clone(), gpu.queue)?;
    let trees = [
        ("timeline_100x100", timeline(100, 100)?),
        ("flat_10000", flat(10_000)?),
    ];
    for (name, tree) in trees {
        r.load(&tree, [1920, 1080])?;
        c.bench_function(&format!("frame/{name}/draw"), |b| {
            b.iter(|| r.draw_and_wait());
        });
        c.bench_function(&format!("frame/{name}/load_and_draw"), |b| {
            b.iter(|| r.load(&tree, [1920, 1080]).and_then(|()| r.draw_and_wait()));
        });
        assert_eq!(r.dropped_tile_entries()?, 0);
        let mut previous = 0.0;
        for (n, stage) in STAGES.iter().enumerate() {
            let runs = 200;
            r.draw_prefix_and_wait(n + 1)?;
            let start = Instant::now();
            for _ in 0..runs {
                r.draw_prefix_and_wait(n + 1)?;
            }
            let total = start.elapsed().as_secs_f64() * 1e3 / f64::from(runs);
            eprintln!(
                "stage {name} {stage}: +{:.3} ms (cumulative {total:.3} ms)",
                total - previous
            );
            previous = total;
        }
    }
    Ok(())
}

criterion_group! {
    name = benches;
    config = Criterion::default().sample_size(10).warm_up_time(std::time::Duration::from_secs(1)).measurement_time(std::time::Duration::from_secs(5));
    targets = bench
}
criterion_main!(benches);
