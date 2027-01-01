//! `Calendar` (SDD `calendar`): 1-3 months selecting a day or range.
//!
//! `single` / `double` / `triple-calendar` are `visible_months` 1-3. `today` is supplied by the
//! host.
//! Pass a `View` target `tag` to `CalendarHit::from_tag` for hit testing.

mod action;
mod state;
mod types;
mod view;

#[cfg(test)]
mod tests;

pub use action::{Calendar, CalendarAction};
pub use state::CalendarState;
pub use types::{CalendarHit, CalendarLabels, CalendarValue};
