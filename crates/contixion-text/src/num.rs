//! Numeric conversions with their assumed ranges. Screen coordinates, glyph sizes and byte
//! positions are below 2^24 and exact in `f32`.

#[expect(
    clippy::cast_precision_loss,
    reason = "argument is at most 2^24, exact in f32"
)]
pub const fn u32_f32(value: u32) -> f32 {
    value as f32
}

#[expect(
    clippy::cast_precision_loss,
    reason = "argument magnitude is at most 2^24, exact in f32"
)]
pub const fn i32_f32(value: i32) -> f32 {
    value as f32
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
    reason = "`as` float-to-int saturates; NaN becomes 0"
)]
pub const fn f32_i32(value: f32) -> i32 {
    value as i32
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "`as` float-to-int saturates; negative and NaN become 0"
)]
pub fn unit_u8(value: f32) -> u8 {
    (value * 255.0).round() as u8
}

pub fn usize_u32(value: usize) -> u32 {
    u32::try_from(value).unwrap_or(u32::MAX)
}

pub fn i32_u8(value: i32) -> u8 {
    u8::try_from(value).unwrap_or(if value < 0 { u8::MIN } else { u8::MAX })
}
