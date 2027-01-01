#[expect(
    clippy::cast_precision_loss,
    reason = "argument is at most 2^24, exact in f32"
)]
pub const fn u32_f32(value: u32) -> f32 {
    value as f32
}

/// Saturates at `u32::MAX`; node and glyph counts are assumed to fit.
pub fn usize_u32(value: usize) -> u32 {
    u32::try_from(value).unwrap_or(u32::MAX)
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "`as` float-to-int saturates; negative and NaN become 0"
)]
pub const fn f32_u32(value: f32) -> u32 {
    value as u32
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "`as` float-to-int saturates; negative and NaN become 0"
)]
pub fn unit_u8(value: f32) -> u8 {
    (value * 255.0).round() as u8
}

pub fn u32_u16(value: u32) -> u16 {
    u16::try_from(value).unwrap_or(u16::MAX)
}
