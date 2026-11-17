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
