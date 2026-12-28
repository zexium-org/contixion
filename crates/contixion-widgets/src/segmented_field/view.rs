use super::state::{Segment, SegmentedField};
use crate::common::Size;
use crate::tokens::{Scale, Theme};
use crate::view::{self, View};

/// SDD `segmented-text-field-rounding`。区切りの間隔 (`segmented-text-field-gap`) は 0。
const SEGMENT_ROUNDING: f32 = 2.0;

impl SegmentedField {
    fn text(&self, segment: Segment) -> String {
        match (segment, self.value(segment)) {
            (Segment::DayPeriod, _) => (if self.is_pm() { "PM" } else { "AM" }).to_owned(),
            (Segment::Year, Some(year)) => format!("{year:04}"),
            (_, Some(value)) => format!("{value:02}"),
            (Segment::Month, None) => "mm".to_owned(),
            (Segment::Day, None) => "dd".to_owned(),
            (Segment::Year, None) => "yyyy".to_owned(),
            (_, None) => "––".to_owned(),
        }
    }

    const fn separator(previous: Segment, next: Segment) -> &'static str {
        match (previous, next) {
            (Segment::Month | Segment::Day, Segment::Day | Segment::Year) => "/",
            (Segment::Hour | Segment::Minute, Segment::Minute | Segment::Second) => ":",
            _ => " ",
        }
    }

    /// 区間を横に並べた描画。焦点の区間は強調色で塗る。
    #[must_use]
    pub fn view(&self, size: Size, disabled: bool, theme: Theme, scale: Scale) -> View {
        let font = view::font(size, scale);
        let color = view::content_color(theme, scale, disabled);
        let subdued = view::subdued_color(theme, scale);
        let mut row = View::row().align_center();
        let mut previous = None;
        for (index, &segment) in self.segments.iter().enumerate() {
            if let Some(previous) = previous {
                row = row.with(View::text(
                    Self::separator(previous, segment),
                    font,
                    400.0,
                    color,
                ));
            }
            previous = Some(segment);
            let focused = !disabled && self.focused == Some(index);
            let ink = if focused {
                view::white(theme, scale)
            } else if self.value(segment).is_none() {
                subdued
            } else {
                color
            };
            let cell = View::row()
                .pad_x(2.0)
                .radius(SEGMENT_ROUNDING)
                .with(View::text(self.text(segment), font, 400.0, ink));
            row = row.with(if focused {
                cell.fill(view::accent_color(theme, scale))
            } else {
                cell
            });
        }
        row
    }
}
