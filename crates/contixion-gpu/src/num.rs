//! 数値変換。前提とする値の範囲を明記する。

/// `value` は 2^24 以下 (画面ピクセルとアトラス座標)。
#[expect(
    clippy::cast_precision_loss,
    reason = "引数は 2^24 以下で f32 が厳密に表せる"
)]
pub const fn u32_f32(value: u32) -> f32 {
    value as f32
}

/// `u32::MAX` 超は `u32::MAX` に飽和する。ノード数とグリフ数は `u32::MAX` 以下であることを前提とする。
pub fn usize_u32(value: usize) -> u32 {
    u32::try_from(value).unwrap_or(u32::MAX)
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

/// 0.0..=1.0 を 0..=255 へ四捨五入する。範囲外は端に飽和する。
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "`as` の float から整数への変換は飽和し、負値と NaN は 0 になる"
)]
pub fn unit_u8(value: f32) -> u8 {
    (value * 255.0).round() as u8
}

/// `u16::MAX` 超は `u16::MAX` に飽和する。
pub fn u32_u16(value: u32) -> u16 {
    u16::try_from(value).unwrap_or(u16::MAX)
}
