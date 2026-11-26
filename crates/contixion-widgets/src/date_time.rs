//! 暦の日付と時刻の値型。`DateField`・`TimeField`・`DatePicker` が共有する。
//!
//! 不正な値 (13 月、2 月 30 日、25 時) は構築できない。暦は先発グレゴリオ暦。
//! 暦の演算 (曜日、日・月の加減) は通算日 (1 年 1 月 1 日 = 0) を介する。外部の暦 crate に依存しない。

use std::cmp::Ordering;

/// 年の範囲。
pub const YEARS: std::ops::RangeInclusive<i32> = 1..=9999;

/// 暦の日付。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CalendarDate {
    year: i32,
    month: u8,
    day: u8,
}

impl CalendarDate {
    /// 範囲外の年・月・日は `None`。
    #[must_use]
    pub fn new(year: i32, month: u8, day: u8) -> Option<Self> {
        (YEARS.contains(&year)
            && (1..=12).contains(&month)
            && (1..=days_in_month(year, month)).contains(&day))
        .then_some(Self { year, month, day })
    }

    /// `YYYY-MM-DD`。
    #[must_use]
    pub fn parse_iso(text: &str) -> Option<Self> {
        let mut parts = text.splitn(3, '-');
        let year = parts.next()?.parse().ok()?;
        let month = parts.next()?.parse().ok()?;
        let day = parts.next()?.parse().ok()?;
        Self::new(year, month, day)
    }

    #[must_use]
    pub const fn year(self) -> i32 {
        self.year
    }

    #[must_use]
    pub const fn month(self) -> u8 {
        self.month
    }

    #[must_use]
    pub const fn day(self) -> u8 {
        self.day
    }
}

impl PartialOrd for CalendarDate {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for CalendarDate {
    fn cmp(&self, other: &Self) -> Ordering {
        (self.year, self.month, self.day).cmp(&(other.year, other.month, other.day))
    }
}

/// 閏年。
#[must_use]
pub const fn is_leap_year(year: i32) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

/// 月の日数。`month` が 1..=12 の外なら 0。
#[must_use]
pub const fn days_in_month(year: i32, month: u8) -> u8 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if is_leap_year(year) => 29,
        2 => 28,
        _ => 0,
    }
}

/// 1 年 1 月 1 日 (月曜) から 400 年周期の日数。
const DAYS_PER_CYCLE: i64 = 146_097;

const fn year_length(year: i32) -> i64 {
    if is_leap_year(year) { 366 } else { 365 }
}

impl CalendarDate {
    /// `YYYY-MM-DD`。`parse_iso` の逆。
    #[must_use]
    pub fn iso(self) -> String {
        format!("{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }

    /// 通算日 (1 年 1 月 1 日 = 0)。
    fn ordinal(self) -> i64 {
        let years = i64::from(self.year - 1);
        let before_year = years * 365 + years / 4 - years / 100 + years / 400;
        let before_month: i64 = (1..self.month)
            .map(|month| i64::from(days_in_month(self.year, month)))
            .sum();
        before_year + before_month + i64::from(self.day - 1)
    }

    /// 通算日から日付へ。範囲外 (負、または 9999 年を超える) は `None`。
    fn from_ordinal(ordinal: i64) -> Option<Self> {
        if ordinal < 0 {
            return None;
        }
        let mut year = i32::try_from(ordinal / DAYS_PER_CYCLE * 400 + 1).ok()?;
        let mut rest = ordinal % DAYS_PER_CYCLE;
        while rest >= year_length(year) {
            rest -= year_length(year);
            year += 1;
        }
        let mut month = 1;
        while month < 12 && rest >= i64::from(days_in_month(year, month)) {
            rest -= i64::from(days_in_month(year, month));
            month += 1;
        }
        Self::new(year, month, u8::try_from(rest + 1).ok()?)
    }

    #[must_use]
    pub fn weekday(self) -> Weekday {
        // 1 年 1 月 1 日は月曜。
        let index = (self.ordinal() + 1).rem_euclid(7);
        Weekday::from_index(u8::try_from(index).unwrap_or(0))
    }

    /// `days` 日後 (負は前)。範囲外は `None`。
    #[must_use]
    pub fn plus_days(self, days: i32) -> Option<Self> {
        Self::from_ordinal(self.ordinal().checked_add(i64::from(days))?)
    }

    /// `months` か月後 (負は前)。移動先の月に同じ日がなければ月末へ丸める。範囲外は `None`。
    #[must_use]
    pub fn plus_months(self, months: i32) -> Option<Self> {
        let target = YearMonth::of(self).shifted(months)?;
        target.date(self.day.min(target.days()))
    }
}

/// 曜日。`Sunday` を 0 とする。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(u8)]
pub enum Weekday {
    #[default]
    Sunday = 0,
    Monday,
    Tuesday,
    Wednesday,
    Thursday,
    Friday,
    Saturday,
}

impl Weekday {
    /// 日曜から土曜までの並び。
    pub const ALL: [Self; 7] = [
        Self::Sunday,
        Self::Monday,
        Self::Tuesday,
        Self::Wednesday,
        Self::Thursday,
        Self::Friday,
        Self::Saturday,
    ];

    /// 7 の剰余で曜日へ (0 = 日曜)。
    #[must_use]
    pub const fn from_index(index: u8) -> Self {
        match index % 7 {
            0 => Self::Sunday,
            1 => Self::Monday,
            2 => Self::Tuesday,
            3 => Self::Wednesday,
            4 => Self::Thursday,
            5 => Self::Friday,
            _ => Self::Saturday,
        }
    }

    /// 日曜を 0 とする番号。
    #[must_use]
    pub const fn index(self) -> u8 {
        self as u8
    }

    /// 週の初日が `start` のとき、この曜日の列 (0..=6)。
    #[must_use]
    pub const fn column(self, start: Self) -> u8 {
        (self.index() + 7 - start.index()) % 7
    }
}

/// 年と月。カレンダーの表示月を表す。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct YearMonth {
    year: i32,
    month: u8,
}

impl YearMonth {
    /// 既定の表示月 (2000 年 1 月)。
    pub const EPOCH: Self = Self {
        year: 2000,
        month: 1,
    };

    /// 範囲外の年・月は `None`。
    #[must_use]
    pub fn new(year: i32, month: u8) -> Option<Self> {
        (YEARS.contains(&year) && (1..=12).contains(&month)).then_some(Self { year, month })
    }

    #[must_use]
    pub const fn of(date: CalendarDate) -> Self {
        Self {
            year: date.year,
            month: date.month,
        }
    }

    #[must_use]
    pub const fn year(self) -> i32 {
        self.year
    }

    #[must_use]
    pub const fn month(self) -> u8 {
        self.month
    }

    /// 月の日数。
    #[must_use]
    pub const fn days(self) -> u8 {
        days_in_month(self.year, self.month)
    }

    /// 月の `day` 日。月の外は `None`。
    #[must_use]
    pub fn date(self, day: u8) -> Option<CalendarDate> {
        CalendarDate::new(self.year, self.month, day)
    }

    /// `months` か月後 (負は前)。範囲外は `None`。
    #[must_use]
    pub fn shifted(self, months: i32) -> Option<Self> {
        let index = i64::from(self.year) * 12 + i64::from(self.month - 1) + i64::from(months);
        Self::new(
            i32::try_from(index.div_euclid(12)).ok()?,
            u8::try_from(index.rem_euclid(12) + 1).ok()?,
        )
    }
}

/// 一日の時刻 (24 時間制)。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TimeOfDay {
    hour: u8,
    minute: u8,
    second: u8,
}

impl TimeOfDay {
    /// 範囲外の時・分・秒は `None`。
    #[must_use]
    pub const fn new(hour: u8, minute: u8, second: u8) -> Option<Self> {
        if hour < 24 && minute < 60 && second < 60 {
            Some(Self {
                hour,
                minute,
                second,
            })
        } else {
            None
        }
    }

    #[must_use]
    pub const fn hour(self) -> u8 {
        self.hour
    }

    #[must_use]
    pub const fn minute(self) -> u8 {
        self.minute
    }

    #[must_use]
    pub const fn second(self) -> u8 {
        self.second
    }
}

/// 時間の表記。SDD の `hourCycle` (`12`, `24`)。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum HourCycle {
    #[default]
    H12,
    H24,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_impossible_dates() {
        assert!(CalendarDate::new(2026, 2, 29).is_none());
        assert!(CalendarDate::new(2024, 2, 29).is_some());
        assert!(CalendarDate::new(2026, 13, 1).is_none());
        assert!(CalendarDate::new(2026, 4, 31).is_none());
        assert!(CalendarDate::new(0, 1, 1).is_none());
    }

    #[test]
    fn leap_year_rules() {
        assert!(is_leap_year(2000));
        assert!(!is_leap_year(1900));
        assert!(is_leap_year(2024));
        assert!(!is_leap_year(2026));
    }

    #[test]
    fn parses_iso_and_orders() {
        let a = CalendarDate::parse_iso("2026-11-25");
        let b = CalendarDate::new(2026, 12, 1);
        assert_eq!(a, CalendarDate::new(2026, 11, 25));
        assert!(a < b);
        assert!(CalendarDate::parse_iso("2026-11").is_none());
        assert!(CalendarDate::parse_iso("x-1-1").is_none());
    }

    #[test]
    fn time_bounds() {
        assert!(TimeOfDay::new(23, 59, 59).is_some());
        assert!(TimeOfDay::new(24, 0, 0).is_none());
        assert!(TimeOfDay::new(0, 60, 0).is_none());
    }

    #[test]
    fn weekday_matches_known_dates() {
        let weekday = |y, m, d| CalendarDate::new(y, m, d).map(CalendarDate::weekday);
        assert_eq!(weekday(2026, 11, 26), Some(Weekday::Thursday));
        assert_eq!(weekday(2026, 11, 1), Some(Weekday::Sunday));
        assert_eq!(weekday(2000, 2, 29), Some(Weekday::Tuesday));
        assert_eq!(weekday(1, 1, 1), Some(Weekday::Monday));
    }

    #[test]
    fn plus_days_crosses_month_and_year() {
        let from = CalendarDate::new(2026, 12, 31);
        assert_eq!(
            from.and_then(|date| date.plus_days(1)),
            CalendarDate::new(2027, 1, 1)
        );
        let leap = CalendarDate::new(2024, 3, 1);
        assert_eq!(
            leap.and_then(|date| date.plus_days(-1)),
            CalendarDate::new(2024, 2, 29)
        );
        let round_trip = CalendarDate::new(2026, 11, 26);
        assert_eq!(
            round_trip
                .and_then(|date| date.plus_days(40_000))
                .and_then(|date| date.plus_days(-40_000)),
            round_trip
        );
    }

    #[test]
    fn plus_days_rejects_out_of_range() {
        assert!(
            CalendarDate::new(1, 1, 1)
                .and_then(|date| date.plus_days(-1))
                .is_none()
        );
        assert!(
            CalendarDate::new(9999, 12, 31)
                .and_then(|date| date.plus_days(1))
                .is_none()
        );
    }

    #[test]
    fn plus_months_clamps_to_month_end() {
        let from = CalendarDate::new(2026, 1, 31);
        assert_eq!(
            from.and_then(|date| date.plus_months(1)),
            CalendarDate::new(2026, 2, 28)
        );
        assert_eq!(
            from.and_then(|date| date.plus_months(-2)),
            CalendarDate::new(2025, 11, 30)
        );
    }

    #[test]
    fn year_month_shifts_and_bounds() {
        let month = YearMonth::new(2026, 11);
        assert_eq!(
            month.and_then(|month| month.shifted(2)),
            YearMonth::new(2027, 1)
        );
        assert_eq!(
            month.and_then(|month| month.shifted(-11)),
            YearMonth::new(2025, 12)
        );
        assert!(YearMonth::new(1, 1).and_then(|m| m.shifted(-1)).is_none());
        assert!(YearMonth::new(2026, 0).is_none());
        assert_eq!(month.map(YearMonth::days), Some(30));
    }

    #[test]
    fn weekday_column_follows_week_start() {
        assert_eq!(Weekday::Sunday.column(Weekday::Sunday), 0);
        assert_eq!(Weekday::Sunday.column(Weekday::Monday), 6);
        assert_eq!(Weekday::Saturday.column(Weekday::Monday), 5);
    }

    #[test]
    fn iso_round_trips() {
        let date = CalendarDate::new(2026, 3, 9);
        assert_eq!(date.map(CalendarDate::iso).as_deref(), Some("2026-03-09"));
        assert_eq!(
            date.map(CalendarDate::iso)
                .as_deref()
                .and_then(CalendarDate::parse_iso),
            date
        );
    }
}
