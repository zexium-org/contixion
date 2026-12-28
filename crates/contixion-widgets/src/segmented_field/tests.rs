use contixion_input::Key;

use super::state::{Precision, Segment, SegmentAction, SegmentedField};
use crate::date_time::{CalendarDate, HourCycle, TimeOfDay};

fn field() -> SegmentedField {
    SegmentedField::date(Precision::Day, HourCycle::H12)
}

fn type_digits(field: &mut SegmentedField, digits: &[u8]) {
    for &digit in digits {
        field.reduce(SegmentAction::Digit(digit));
    }
}

#[test]
fn typing_fills_month_day_year_and_advances() {
    let mut field = field();
    field.reduce(SegmentAction::SetFocused(Some(0)));
    type_digits(&mut field, &[1, 1, 2, 5, 2, 0, 2, 6]);
    assert_eq!(field.date_value(), CalendarDate::new(2026, 11, 25));
    assert_eq!(field.focused(), Some(2));
}

#[test]
fn single_digit_month_that_cannot_extend_advances() {
    let mut field = field();
    field.reduce(SegmentAction::SetFocused(Some(0)));
    type_digits(&mut field, &[3]);
    assert_eq!(field.focused(), Some(1));
}

#[test]
fn day_follows_month_length() {
    let mut field = field();
    field.set_date(CalendarDate::new(2026, 1, 31));
    field.reduce(SegmentAction::SetFocused(Some(0)));
    field.reduce(SegmentAction::Increment);
    assert_eq!(field.date_value(), CalendarDate::new(2026, 2, 28));
}

#[test]
fn arrows_wrap() {
    let mut field = field();
    field.set_date(CalendarDate::new(2026, 12, 1));
    field.reduce(SegmentAction::SetFocused(Some(0)));
    field.reduce(SegmentAction::Increment);
    assert_eq!(field.date_value(), CalendarDate::new(2026, 1, 1));
    field.reduce(SegmentAction::Decrement);
    assert_eq!(field.date_value(), CalendarDate::new(2026, 12, 1));
}

#[test]
fn empty_segment_steps_to_bounds() {
    let mut field = field();
    field.reduce(SegmentAction::SetFocused(Some(0)));
    field.reduce(SegmentAction::Decrement);
    assert_eq!(field.value(Segment::Month), Some(12));
}

#[test]
fn clear_empties_the_focused_segment() {
    let mut field = field();
    field.set_date(CalendarDate::new(2026, 11, 25));
    field.reduce(SegmentAction::SetFocused(Some(1)));
    field.reduce(SegmentAction::Clear);
    assert!(field.date_value().is_none());
    assert_eq!(field.value(Segment::Month), Some(11));
}

#[test]
fn twelve_hour_clock_keeps_period() {
    let mut field = SegmentedField::time(Precision::Minute, HourCycle::H12);
    field.set_time(TimeOfDay::new(15, 30, 0));
    assert_eq!(field.value(Segment::Hour), Some(3));
    field.reduce(SegmentAction::SetFocused(Some(2)));
    field.reduce(SegmentAction::Increment);
    assert_eq!(field.time_value(), TimeOfDay::new(3, 30, 0));
    field.reduce(SegmentAction::Increment);
    assert_eq!(field.time_value(), TimeOfDay::new(15, 30, 0));
}

#[test]
fn midnight_and_noon_display_twelve() {
    let mut field = SegmentedField::time(Precision::Hour, HourCycle::H12);
    field.set_time(TimeOfDay::new(0, 0, 0));
    assert_eq!(field.value(Segment::Hour), Some(12));
    field.set_time(TimeOfDay::new(12, 0, 0));
    assert_eq!(field.value(Segment::Hour), Some(12));
    assert!(field.is_pm());
}

#[test]
fn twenty_four_hour_clock_has_no_period() {
    let field = SegmentedField::time(Precision::Second, HourCycle::H24);
    assert_eq!(
        field.segments(),
        &[Segment::Hour, Segment::Minute, Segment::Second]
    );
}

#[test]
fn precision_selects_segments() {
    let field = SegmentedField::date(Precision::Minute, HourCycle::H24);
    assert_eq!(field.segments().len(), 5);
    assert_eq!(field.segments().last(), Some(&Segment::Minute));
}

#[test]
fn keys_map_to_actions() {
    assert_eq!(
        SegmentAction::from_key(Key::ArrowUp),
        Some(SegmentAction::Increment)
    );
    assert_eq!(
        SegmentAction::from_key(Key::Character('7')),
        Some(SegmentAction::Digit(7))
    );
    assert_eq!(SegmentAction::from_key(Key::Character('a')), None);
    assert_eq!(SegmentAction::from_key(Key::Enter), None);
}

#[test]
fn relayout_keeps_values() {
    let mut field = SegmentedField::date(Precision::Day, HourCycle::H12);
    field.set_date(CalendarDate::new(2026, 11, 25));
    field.relayout(SegmentedField::date(Precision::Hour, HourCycle::H24));
    assert_eq!(field.segments().len(), 4);
    assert_eq!(field.date_value(), CalendarDate::new(2026, 11, 25));
}

#[test]
fn focus_moves_stay_in_range() {
    let mut field = field();
    field.reduce(SegmentAction::FocusPrevious);
    assert_eq!(field.focused(), Some(2));
    field.reduce(SegmentAction::FocusNext);
    assert_eq!(field.focused(), Some(2));
    field.reduce(SegmentAction::SetFocused(Some(9)));
    assert_eq!(field.focused(), None);
}
