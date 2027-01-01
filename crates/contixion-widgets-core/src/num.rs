#[expect(
    clippy::cast_precision_loss,
    reason = "argument is at most 2^24, exact in f32"
)]
#[must_use]
pub const fn usize_f32(value: usize) -> f32 {
    value as f32
}

#[expect(
    clippy::cast_precision_loss,
    reason = "argument is at most 2^24, exact in f32"
)]
#[must_use]
pub const fn u32_f32(value: u32) -> f32 {
    value as f32
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "`as` float-to-int saturates; negative and NaN become 0"
)]
#[must_use]
pub const fn f32_usize(value: f32) -> usize {
    value as usize
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "`as` float-to-int saturates; negative and NaN become 0"
)]
#[must_use]
pub const fn f32_u32(value: f32) -> u32 {
    value as u32
}

/// Within `f32` range; only precision is lost.
#[expect(
    clippy::cast_possible_truncation,
    reason = "argument is within f32 range; only precision is lost"
)]
#[must_use]
pub const fn f64_f32(value: f64) -> f32 {
    value as f32
}

#[must_use]
pub fn range_ratio(value: f64, min: f64, max: f64) -> f32 {
    let span = max - min;
    if span.abs() < f64::EPSILON {
        0.0
    } else {
        f64_f32(((value - min) / span).clamp(0.0, 1.0))
    }
}
