//! Shared segmented date/time input. Only in-range values are kept, day is clamped to the month,
//! and hours are stored as 24-hour.

mod state;
#[cfg(test)]
mod tests;
mod view;

pub use state::{Precision, Segment, SegmentAction, SegmentedField};
