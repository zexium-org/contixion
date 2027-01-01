use contixion_design_data::components::CalendarVisibleMonths;

use crate::date_time::{CalendarDate, Weekday, YearMonth};

/// Offset so hit tags do not collide with `CalendarPart` values.
const HIT_TAG_BASE: u32 = 1 << 24;
pub(super) const PREVIOUS_TAG: u32 = HIT_TAG_BASE;
pub(super) const NEXT_TAG: u32 = HIT_TAG_BASE + 1;
const DAY_TAG_BASE: u32 = HIT_TAG_BASE + 2;
const DAYS_PER_MONTH_TAG: u32 = 31;
const DAYS_PER_YEAR_TAG: u32 = 12 * DAYS_PER_MONTH_TAG;

pub(super) fn day_tag(date: CalendarDate) -> u32 {
    let year = u32::try_from(date.year()).unwrap_or(0);
    DAY_TAG_BASE
        + year * DAYS_PER_YEAR_TAG
        + u32::from(date.month() - 1) * DAYS_PER_MONTH_TAG
        + u32::from(date.day() - 1)
}

fn day_from_index(index: u32) -> Option<CalendarDate> {
    let year = i32::try_from(index / DAYS_PER_YEAR_TAG).ok()?;
    let rest = index % DAYS_PER_YEAR_TAG;
    let month = u8::try_from(rest / DAYS_PER_MONTH_TAG + 1).ok()?;
    let day = u8::try_from(rest % DAYS_PER_MONTH_TAG + 1).ok()?;
    CalendarDate::new(year, month, day)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CalendarHit {
    Previous,
    Next,
    Day(CalendarDate),
}

impl CalendarHit {
    #[must_use]
    pub fn from_tag(tag: u32) -> Option<Self> {
        match tag {
            PREVIOUS_TAG => Some(Self::Previous),
            NEXT_TAG => Some(Self::Next),
            _ => tag
                .checked_sub(DAY_TAG_BASE)
                .and_then(day_from_index)
                .map(Self::Day),
        }
    }
}

/// Cannot represent an end without a start, or start after end.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CalendarValue {
    #[default]
    Empty,
    Day(CalendarDate),
    Anchor(CalendarDate),
    Range(CalendarDate, CalendarDate),
}

pub(super) fn ordered(a: CalendarDate, b: CalendarDate) -> (CalendarDate, CalendarDate) {
    if b < a { (b, a) } else { (a, b) }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CalendarLabels {
    months: [String; 12],
    weekdays: [String; 7],
    year_first: bool,
    year_unit: String,
}

impl Default for CalendarLabels {
    fn default() -> Self {
        Self {
            months: [
                "January",
                "February",
                "March",
                "April",
                "May",
                "June",
                "July",
                "August",
                "September",
                "October",
                "November",
                "December",
            ]
            .map(String::from),
            weekdays: ["S", "M", "T", "W", "T", "F", "S"].map(String::from),
            year_first: false,
            year_unit: String::new(),
        }
    }
}

impl CalendarLabels {
    #[must_use]
    pub fn japanese() -> Self {
        Self {
            months: [
                "1\u{6708}",
                "2\u{6708}",
                "3\u{6708}",
                "4\u{6708}",
                "5\u{6708}",
                "6\u{6708}",
                "7\u{6708}",
                "8\u{6708}",
                "9\u{6708}",
                "10\u{6708}",
                "11\u{6708}",
                "12\u{6708}",
            ]
            .map(String::from),
            weekdays: [
                "\u{65e5}", "\u{6708}", "\u{706b}", "\u{6c34}", "\u{6728}", "\u{91d1}", "\u{571f}",
            ]
            .map(String::from),
            year_first: true,
            year_unit: "\u{5e74}".to_owned(),
        }
    }

    #[must_use]
    pub fn title(&self, month: YearMonth) -> String {
        let name = self
            .months
            .get(usize::from(month.month() - 1))
            .map_or("", String::as_str);
        let year = format!("{}{}", month.year(), self.year_unit);
        if self.year_first {
            format!("{year} {name}")
        } else {
            format!("{name} {year}")
        }
    }

    #[must_use]
    pub fn weekday(&self, weekday: Weekday) -> &str {
        self.weekdays
            .get(usize::from(weekday.index()))
            .map_or("", String::as_str)
    }
}

pub(super) const fn month_count(visible: CalendarVisibleMonths) -> u8 {
    match visible {
        CalendarVisibleMonths::N1 => 1,
        CalendarVisibleMonths::N2 => 2,
        CalendarVisibleMonths::N3 => 3,
    }
}
