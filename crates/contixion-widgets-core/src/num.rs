//! 数値変換。前提とする値の範囲を明記する。

/// `value` は 2^24 以下 (要素数と添字)。
#[expect(
    clippy::cast_precision_loss,
    reason = "引数は 2^24 以下で f32 が厳密に表せる"
)]
#[must_use]
pub const fn usize_f32(value: usize) -> f32 {
    value as f32
}

/// `value` は 2^24 以下 (ウィンドウ寸法)。
#[expect(
    clippy::cast_precision_loss,
    reason = "引数は 2^24 以下で f32 が厳密に表せる"
)]
#[must_use]
pub const fn u32_f32(value: u32) -> f32 {
    value as f32
}

/// 小数部を切り捨てる。負値と `NaN` は 0 に飽和する。
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "`as` の float から整数への変換は飽和し、負値と NaN は 0 になる"
)]
#[must_use]
pub const fn f32_usize(value: f32) -> usize {
    value as usize
}

/// 小数部を切り捨てる。負値と `NaN` は 0 に飽和する。
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "`as` の float から整数への変換は飽和し、負値と NaN は 0 になる"
)]
#[must_use]
pub const fn f32_u32(value: f32) -> u32 {
    value as u32
}

/// `value` は f32 の範囲内 (比率、dB 値)。精度だけが f32 へ丸められる。
#[expect(
    clippy::cast_possible_truncation,
    reason = "引数は f32 の範囲内で、失われるのは精度だけである"
)]
#[must_use]
pub const fn f64_f32(value: f64) -> f32 {
    value as f32
}

/// `value` を `[min, max]` に対する `[0, 1]` の比率にする。範囲が空のときは 0。
#[must_use]
pub fn range_ratio(value: f64, min: f64, max: f64) -> f32 {
    let span = max - min;
    if span.abs() < f64::EPSILON {
        0.0
    } else {
        f64_f32(((value - min) / span).clamp(0.0, 1.0))
    }
}
