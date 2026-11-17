//! `text/shape_1000_lines` (41-48 ms) と `text/shape_1000_lines_keep` (21 ms) の差の要因を分解する。
//! 要因: 結果の保持 (破棄 / 保持)、`Shaper` の破棄位置 (計測内 / 外)、プロセス内の実行位置。
//! 変種: `discard_inside` = `text/shape_1000_lines`, `keep_outside` = `text/shape_1000_lines_keep`。
//! 実行: `cargo bench -p contixion-text --bench shape_order -- all [rounds]`
//!       `cargo bench -p contixion-text --bench shape_order -- <変種名> [samples]` (プロセス内の最初に 1 変種のみ)
//! 各試行で、実時間、スレッドの CPU 時間、実行待ち時間、マイナーページフォルト数、確保回数を記録する。

use std::alloc::{GlobalAlloc, Layout, System};
use std::error::Error;
use std::hint::black_box;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::time::Instant;

use contixion_fixtures::mixed_lines;
use contixion_text::{FontSystem, Shaper, TextStyle};

const LINES: usize = 1000;

static ALLOCS: AtomicU64 = AtomicU64::new(0);
static REALLOCS: AtomicU64 = AtomicU64::new(0);
static FREES: AtomicU64 = AtomicU64::new(0);
static BYTES: AtomicU64 = AtomicU64::new(0);

struct Counting;

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOCS.fetch_add(1, Relaxed);
        BYTES.fetch_add(layout.size() as u64, Relaxed);
        unsafe { System.alloc(layout) }
    }
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        ALLOCS.fetch_add(1, Relaxed);
        BYTES.fetch_add(layout.size() as u64, Relaxed);
        unsafe { System.alloc_zeroed(layout) }
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        REALLOCS.fetch_add(1, Relaxed);
        BYTES.fetch_add(new_size as u64, Relaxed);
        unsafe { System.realloc(ptr, layout, new_size) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        FREES.fetch_add(1, Relaxed);
        unsafe { System.dealloc(ptr, layout) }
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

#[derive(Clone, Copy)]
struct Variant {
    name: &'static str,
    keep: bool,
    drop_inside: bool,
}

const VARIANTS: [Variant; 4] = [
    Variant {
        name: "discard_inside",
        keep: false,
        drop_inside: true,
    },
    Variant {
        name: "discard_outside",
        keep: false,
        drop_inside: false,
    },
    Variant {
        name: "keep_inside",
        keep: true,
        drop_inside: true,
    },
    Variant {
        name: "keep_outside",
        keep: true,
        drop_inside: false,
    },
];

struct Probe {
    at: Instant,
    cpu_ns: u64,
    wait_ns: u64,
    minflt: u64,
    allocs: u64,
    reallocs: u64,
    frees: u64,
    bytes: u64,
}

fn thread_counters() -> (u64, u64, u64) {
    let sched = std::fs::read_to_string("/proc/thread-self/schedstat").unwrap_or_default();
    let mut f = sched
        .split_whitespace()
        .map(|v| v.parse::<u64>().unwrap_or(0));
    let (cpu, wait) = (f.next().unwrap_or(0), f.next().unwrap_or(0));
    let stat = std::fs::read_to_string("/proc/thread-self/stat").unwrap_or_default();
    let minflt = stat
        .rsplit_once(')')
        .and_then(|(_, rest)| rest.split_whitespace().nth(7))
        .and_then(|v| v.parse().ok())
        .unwrap_or(0);
    (cpu, wait, minflt)
}

impl Probe {
    fn start() -> Self {
        let (cpu_ns, wait_ns, minflt) = thread_counters();
        let probe = Self {
            at: Instant::now(),
            cpu_ns,
            wait_ns,
            minflt,
            allocs: ALLOCS.load(Relaxed),
            reallocs: REALLOCS.load(Relaxed),
            frees: FREES.load(Relaxed),
            bytes: BYTES.load(Relaxed),
        };
        Self {
            at: Instant::now(),
            ..probe
        }
    }

    fn since(&self) -> Sample {
        let wall_ms = self.at.elapsed().as_secs_f64() * 1e3;
        let (allocs, reallocs, frees, bytes) = (
            ALLOCS.load(Relaxed) - self.allocs,
            REALLOCS.load(Relaxed) - self.reallocs,
            FREES.load(Relaxed) - self.frees,
            BYTES.load(Relaxed) - self.bytes,
        );
        let (cpu_ns, wait_ns, minflt) = thread_counters();
        Sample {
            wall_ms,
            cpu_ms: counter(cpu_ns - self.cpu_ns) / 1e6,
            wait_ms: counter(wait_ns - self.wait_ns) / 1e6,
            minflt: counter(minflt - self.minflt),
            allocs: counter(allocs),
            reallocs: counter(reallocs),
            frees: counter(frees),
            mib: counter(bytes) / (1024.0 * 1024.0),
        }
    }
}

/// 計測カウンタを `f64` へ変換する。値は 2^52 未満。
#[expect(clippy::cast_precision_loss, reason = "計測カウンタは 2^52 未満")]
const fn counter(value: u64) -> f64 {
    value as f64
}

#[derive(Clone, Copy)]
struct Sample {
    wall_ms: f64,
    cpu_ms: f64,
    wait_ms: f64,
    minflt: f64,
    allocs: f64,
    reallocs: f64,
    frees: f64,
    mib: f64,
}

fn run(
    v: Variant,
    fonts: &mut FontSystem,
    texts: &[String],
    style: TextStyle,
) -> Result<Sample, Box<dyn Error>> {
    let probe = Probe::start();
    let mut shaper = Shaper::new();
    let mut kept = Vec::with_capacity(if v.keep { texts.len() } else { 0 });
    for t in texts {
        let line = shaper.shape(fonts, t, &style)?;
        black_box(&line);
        if v.keep {
            kept.push(line);
        }
    }
    let mut held = Some((shaper, kept));
    if v.drop_inside {
        held = None;
    }
    let sample = probe.since();
    drop(held);
    Ok(sample)
}

fn median(values: impl Iterator<Item = f64>) -> f64 {
    let mut v: Vec<f64> = values.collect();
    v.sort_by(f64::total_cmp);
    v.get(v.len() / 2).copied().unwrap_or(f64::NAN)
}

fn summarize(name: &str, samples: &[Sample]) -> f64 {
    let m = |f: fn(&Sample) -> f64| median(samples.iter().map(f));
    let wall = m(|s| s.wall_ms);
    let (min, max) = samples.iter().fold((f64::MAX, 0.0f64), |(lo, hi), s| {
        (lo.min(s.wall_ms), hi.max(s.wall_ms))
    });
    println!(
        "{name:<16} n={:<3} wall_ms med {wall:>7.3} min {min:>7.3} max {max:>7.3} | cpu_ms {:>7.3} wait_ms {:>6.3} minflt {:>6.0} allocs {:>6.0} reallocs {:>5.0} frees {:>6.0} MiB {:>6.2}",
        samples.len(),
        m(|s| s.cpu_ms),
        m(|s| s.wait_ms),
        m(|s| s.minflt),
        m(|s| s.allocs),
        m(|s| s.reallocs),
        m(|s| s.frees),
        m(|s| s.mib),
    );
    wall
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = std::env::args()
        .skip(1)
        .filter(|a| !a.starts_with("--"))
        .collect();
    let mode = args.first().map_or("all", String::as_str);
    let count: usize = args
        .get(1)
        .and_then(|v| v.parse().ok())
        .unwrap_or(if mode == "all" { 20 } else { 30 });
    let mut fonts = FontSystem::system()?;
    let style = TextStyle {
        size: 12.0,
        ..TextStyle::default()
    };
    let texts = mixed_lines(LINES);

    if mode != "all" {
        let v = *VARIANTS
            .iter()
            .find(|v| v.name == mode)
            .ok_or_else(|| format!("unknown variant: {mode}"))?;
        let samples = (0..count)
            .map(|_| run(v, &mut fonts, &texts, style))
            .collect::<Result<Vec<Sample>, _>>()?;
        for (i, s) in samples.iter().take(5).enumerate() {
            println!(
                "{} sample {i}: wall_ms {:.3} cpu_ms {:.3} minflt {:.0}",
                v.name, s.wall_ms, s.cpu_ms, s.minflt
            );
        }
        summarize(v.name, &samples);
        summarize("excluding_first", samples.get(1..).unwrap_or_default());
        return Ok(());
    }

    let mut by_variant: [Vec<Sample>; 4] = Default::default();
    let mut by_position: [Vec<f64>; 4] = Default::default();
    for round in 0..count {
        for (position, samples) in by_position.iter_mut().enumerate() {
            let index = (round + position) % VARIANTS.len();
            let (variant, bucket) = VARIANTS
                .get(index)
                .zip(by_variant.get_mut(index))
                .ok_or("variant index out of range")?;
            let s = run(*variant, &mut fonts, &texts, style)?;
            bucket.push(s);
            samples.push(s.wall_ms);
        }
    }
    let wall: Vec<f64> = VARIANTS
        .iter()
        .zip(&by_variant)
        .map(|(v, s)| summarize(v.name, s))
        .collect();
    for (p, w) in by_position.iter().enumerate() {
        println!("position {p}: wall_ms med {:.3}", median(w.iter().copied()));
    }
    let &[w0, w1, w2, w3] = wall.as_slice() else {
        return Err("expected 4 variants".into());
    };
    let discard = f64::midpoint(w0, w1);
    let keep = f64::midpoint(w2, w3);
    let inside = f64::midpoint(w0, w2);
    let outside = f64::midpoint(w1, w3);
    println!("effect_discard_minus_keep_ms: {:.3}", discard - keep);
    println!("effect_inside_minus_outside_ms: {:.3}", inside - outside);
    println!(
        "effect_position0_minus_position3_ms: {:.3}",
        median(by_position[0].iter().copied()) - median(by_position[3].iter().copied())
    );
    Ok(())
}
