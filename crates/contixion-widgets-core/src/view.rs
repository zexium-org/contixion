//! ウィジェットの描画記述。
//!
//! ウィジェットは `View` を返す。ホストは `View::build` で `Tree` を構築し、
//! 返された `Placed` の矩形 (レイアウト結果) にテキストを描く。

mod builder;
mod color;
mod shapes;
mod text_edit;
mod types;

#[cfg(test)]
mod tests;

pub use color::{
    RING_WIDTH, accent_color, bar_gap, content_color, font, gray, inverse_color, line_height,
    subdued_color, subdued_content_color, token_color, white,
};
pub use shapes::{
    FieldStyle, Interaction, SliderTrack, arc_dots, bar, disc, field, field_text, focus_ring,
    on_circle, ring, slider_track, surface,
};
pub use text_edit::{
    area_caret_offset, area_row_offsets, caret_offset, hard_lines, text_area, text_edit,
};
pub use types::{
    Aria, Built, CLEAR, IconRun, Measure, PREVIEW, Placed, PlacedAria, PlacedIcon, TextRun, View,
};
