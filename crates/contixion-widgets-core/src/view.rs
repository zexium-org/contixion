//! Widget draw descriptions. Hosts build a `Tree` with `View::build` and draw text into the
//! `Placed` rects.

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
