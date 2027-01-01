use contixion_widgets::TextRun;

pub mod showcases;

mod analyze;
mod samples_a;
mod samples_b;

pub use analyze::run_appearance_tests;
#[allow(unused_imports)]
use samples_a::*;
#[allow(unused_imports)]
use samples_b::*;

const VIEWPORT: [f32; 2] = [800.0, 600.0];

/// Deterministic text size: 1.0 em per full-width char, 0.55 em otherwise, 1.3 em tall.
pub fn measure(run: &TextRun) -> [f32; 2] {
    let width: f32 = run
        .text
        .chars()
        .map(|c| if (c as u32) >= 0x2E80 { 1.0 } else { 0.55 })
        .sum();
    [width * run.size, run.size * 1.3]
}
