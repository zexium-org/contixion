//! 数値変換。変換元と変換先の組ごとに 1 関数へ集約し、前提とする値の範囲を明記する。
//!
//! 画面座標・グリフ寸法・バイト位置は 2^24 未満であり、`f32` で厳密に表せる。

/// `value` は 2^24 以下。
#[expect(
    clippy::cast_precision_loss,
    reason = "引数は 2^24 以下で f32 が厳密に表せる"
)]
pub const fn u32_f32(value: u32) -> f32 {
    value as f32
}

/// `value` は 2^24 以下。
#[expect(
    clippy::cast_precision_loss,
    reason = "引数は 2^24 以下で f32 が厳密に表せる"
)]
pub const fn usize_f32(value: usize) -> f32 {
    value as f32
}

/// `value` の絶対値は 2^24 以下。
#[expect(
    clippy::cast_precision_loss,
    reason = "引数の絶対値は 2^24 以下で f32 が厳密に表せる"
)]
pub const fn i32_f32(value: i32) -> f32 {
    value as f32
}

/// 小数部を切り捨てる。負値と `NaN` は 0、`u32::MAX` 超は `u32::MAX` に飽和する。
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "`as` の float から整数への変換は飽和し、負値と NaN は 0 になる"
)]
pub const fn f32_u32(value: f32) -> u32 {
    value as u32
}

/// 小数部を切り捨てる。負値と `NaN` は 0 に飽和する。
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "`as` の float から整数への変換は飽和し、負値と NaN は 0 になる"
)]
pub const fn f32_usize(value: f32) -> usize {
    value as usize
}

/// 小数部を切り捨てる。`NaN` は 0、範囲外は `i32` の端に飽和する。
#[expect(
    clippy::cast_possible_truncation,
    reason = "`as` の float から整数への変換は飽和し、NaN は 0 になる"
)]
pub const fn f32_i32(value: f32) -> i32 {
    value as i32
}

/// 0.0..=1.0 を 0..=255 へ四捨五入する。範囲外は端に飽和する。
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "`as` の float から整数への変換は飽和し、負値と NaN は 0 になる"
)]
pub fn unit_u8(value: f32) -> u8 {
    (value * 255.0).round() as u8
}

/// テキストのバイト位置と添字は `u32::MAX` 以下であることを前提とする。
///
/// # Panics
///
/// `value` が `u32::MAX` を超えると panic する。
pub fn usize_u32(value: usize) -> u32 {
    u32::try_from(value).expect("値が u32 の範囲を超えた")
}
