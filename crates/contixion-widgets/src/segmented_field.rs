//! 日付・時刻の区間入力の共通部。`DateField`・`TimeField`・`DatePicker` が使う。
//!
//! 区間 (`Segment`) ごとに値を持ち、矢印・数字・消去の操作で更新する。月・日・年・時・分・秒の値は、
//! 範囲内の値だけを保持する (範囲外の数字は新しい入力として扱う)。日は月と年の変更で月の日数へ丸める。
//! 時は 24 時間制で保持し、12 時間制の表示は `DayPeriod` と合わせて導く。

/// SDD `segmented-text-field-rounding`。区切りの間隔 (`segmented-text-field-gap`) は 0。
const SEGMENT_ROUNDING: f32 = 2.0;

use contixion_input::Key;

use crate::common::Size;
use crate::date_time::{CalendarDate, HourCycle, TimeOfDay, days_in_month};
use crate::tokens::{Scale, Theme};
use crate::view::{self, View};

/// 区間の種類。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Segment {
    Month,
    Day,
    Year,
    Hour,
    Minute,
    Second,
    DayPeriod,
}

/// 入力の細かさ。SDD の `granularity`。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Precision {
    Day,
    Hour,
    Minute,
    Second,
}

/// 区間への操作。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SegmentAction {
    /// 範囲外は `None` にする。
    SetFocused(Option<usize>),
    FocusNext,
    FocusPrevious,
    Increment,
    Decrement,
    /// `0..=9` 以外は無視する。
    Digit(u8),
    Clear,
}

impl SegmentAction {
    /// キーに対応する操作。上下は値、左右は区間の移動、数字は入力、Backspace と Delete は消去。
    #[must_use]
    pub fn from_key(key: Key) -> Option<Self> {
        match key {
            Key::ArrowUp => Some(Self::Increment),
            Key::ArrowDown => Some(Self::Decrement),
            Key::ArrowLeft => Some(Self::FocusPrevious),
            Key::ArrowRight => Some(Self::FocusNext),
            Key::Backspace | Key::Delete => Some(Self::Clear),
            Key::Character(c) => c
                .to_digit(10)
                .and_then(|d| u8::try_from(d).ok())
                .map(Self::Digit),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SegmentedField {
    segments: Vec<Segment>,
    cycle: HourCycle,
    year: Option<i32>,
    month: Option<u8>,
    day: Option<u8>,
    /// 0..=23。
    hour: Option<u8>,
    minute: Option<u8>,
    second: Option<u8>,
    /// `hour` が空のときの午前・午後の選択。`hour` があればそれに従う。
    pm: bool,
    focused: Option<usize>,
    /// 焦点の区間に入力した数字 (値, 桁数)。
    typed: Option<(u32, u8)>,
}

fn narrow(value: u32) -> u8 {
    u8::try_from(value).unwrap_or(u8::MAX)
}

fn time_segments(precision: Precision, cycle: HourCycle) -> impl Iterator<Item = Segment> {
    [
        Some(Segment::Hour),
        (precision >= Precision::Minute).then_some(Segment::Minute),
        (precision >= Precision::Second).then_some(Segment::Second),
        (cycle == HourCycle::H12).then_some(Segment::DayPeriod),
    ]
    .into_iter()
    .flatten()
}

impl SegmentedField {
    const fn with_segments(segments: Vec<Segment>, cycle: HourCycle) -> Self {
        Self {
            segments,
            cycle,
            year: None,
            month: None,
            day: None,
            hour: None,
            minute: None,
            second: None,
            pm: false,
            focused: None,
            typed: None,
        }
    }

    /// 月・日・年に、`precision` までの時刻の区間を続ける。
    #[must_use]
    pub fn date(precision: Precision, cycle: HourCycle) -> Self {
        let date = [Segment::Month, Segment::Day, Segment::Year];
        let segments = if precision == Precision::Day {
            date.to_vec()
        } else {
            date.into_iter()
                .chain(time_segments(precision, cycle))
                .collect()
        };
        Self::with_segments(segments, cycle)
    }

    /// 時刻だけ。`Precision::Day` は `Precision::Hour` として扱う。
    #[must_use]
    pub fn time(precision: Precision, cycle: HourCycle) -> Self {
        Self::with_segments(time_segments(precision, cycle).collect(), cycle)
    }

    /// 区間の並びと時間の表記を `layout` のものへ替える。値は保ち、焦点は外す。
    pub fn relayout(&mut self, layout: Self) {
        self.segments = layout.segments;
        self.cycle = layout.cycle;
        self.focused = None;
        self.typed = None;
        if let Some(hour) = self.hour {
            self.pm = hour >= 12;
        }
    }

    #[must_use]
    pub const fn cycle(&self) -> HourCycle {
        self.cycle
    }

    #[must_use]
    pub fn segments(&self) -> &[Segment] {
        &self.segments
    }

    #[must_use]
    pub const fn focused(&self) -> Option<usize> {
        self.focused
    }

    #[must_use]
    pub fn focused_segment(&self) -> Option<Segment> {
        self.focused
            .and_then(|index| self.segments.get(index).copied())
    }

    /// 年・月・日がそろい、実在する日付のときだけ `Some`。
    #[must_use]
    pub fn date_value(&self) -> Option<CalendarDate> {
        CalendarDate::new(self.year?, self.month?, self.day?)
    }

    /// 区間に含まれる時・分・秒がそろったときだけ `Some`。含まれない分と秒は 0。
    #[must_use]
    pub fn time_value(&self) -> Option<TimeOfDay> {
        let needs = |segment| self.segments.contains(&segment);
        let minute = if needs(Segment::Minute) {
            self.minute?
        } else {
            0
        };
        let second = if needs(Segment::Second) {
            self.second?
        } else {
            0
        };
        TimeOfDay::new(self.hour?, minute, second)
    }

    pub fn set_date(&mut self, date: Option<CalendarDate>) {
        self.year = date.map(CalendarDate::year);
        self.month = date.map(CalendarDate::month);
        self.day = date.map(CalendarDate::day);
        self.typed = None;
    }

    pub fn set_time(&mut self, time: Option<TimeOfDay>) {
        self.hour = time.map(TimeOfDay::hour);
        self.minute = time.map(TimeOfDay::minute);
        self.second = time.map(TimeOfDay::second);
        if let Some(hour) = self.hour {
            self.pm = hour >= 12;
        }
        self.typed = None;
    }

    /// 含まれる区間がすべて埋まっているか。
    #[must_use]
    pub fn is_complete(&self) -> bool {
        self.segments
            .iter()
            .all(|&segment| segment == Segment::DayPeriod || self.value(segment).is_some())
    }

    fn bounds(&self, segment: Segment) -> (u32, u32) {
        match segment {
            Segment::Month => (1, 12),
            Segment::Day => (
                1,
                u32::from(
                    self.month
                        .map_or(31, |month| days_in_month(self.year.unwrap_or(2000), month)),
                ),
            ),
            Segment::Year => (1, 9999),
            Segment::Hour => match self.cycle {
                HourCycle::H12 => (1, 12),
                HourCycle::H24 => (0, 23),
            },
            Segment::Minute | Segment::Second => (0, 59),
            Segment::DayPeriod => (0, 1),
        }
    }

    /// 表示する値。12 時間制の時は 1..=12。
    fn value(&self, segment: Segment) -> Option<u32> {
        match segment {
            Segment::Month => self.month.map(u32::from),
            Segment::Day => self.day.map(u32::from),
            Segment::Year => self.year.and_then(|year| u32::try_from(year).ok()),
            Segment::Hour => self.hour.map(|hour| match self.cycle {
                HourCycle::H12 if hour % 12 == 0 => 12,
                HourCycle::H12 => u32::from(hour % 12),
                HourCycle::H24 => u32::from(hour),
            }),
            Segment::Minute => self.minute.map(u32::from),
            Segment::Second => self.second.map(u32::from),
            Segment::DayPeriod => Some(u32::from(self.is_pm())),
        }
    }

    fn is_pm(&self) -> bool {
        self.hour.map_or(self.pm, |hour| hour >= 12)
    }

    fn store(&mut self, segment: Segment, value: Option<u32>) {
        match segment {
            Segment::Month => self.month = value.map(narrow),
            Segment::Day => self.day = value.map(narrow),
            Segment::Year => self.year = value.and_then(|year| i32::try_from(year).ok()),
            Segment::Hour => {
                self.hour = value.map(|value| match self.cycle {
                    HourCycle::H12 => narrow(value % 12) + if self.pm { 12 } else { 0 },
                    HourCycle::H24 => narrow(value),
                });
                if let Some(hour) = self.hour {
                    self.pm = hour >= 12;
                }
            }
            Segment::Minute => self.minute = value.map(narrow),
            Segment::Second => self.second = value.map(narrow),
            Segment::DayPeriod => {}
        }
        self.clamp_day();
    }

    /// 日を月の日数へ丸める。
    fn clamp_day(&mut self) {
        if let (Some(day), Some(month)) = (self.day, self.month) {
            self.day = Some(day.min(days_in_month(self.year.unwrap_or(2000), month)));
        }
    }

    fn toggle_period(&mut self) {
        self.pm = !self.pm;
        self.hour = self.hour.map(|hour| (hour + 12) % 24);
    }

    fn step(&mut self, delta: i64) {
        self.typed = None;
        let Some(segment) = self.focused_segment() else {
            return;
        };
        if segment == Segment::DayPeriod {
            self.toggle_period();
            return;
        }
        let (low, high) = self.bounds(segment);
        let next = match self.value(segment) {
            None if delta > 0 => low,
            None => high,
            Some(current) => {
                let span = i64::from(high - low + 1);
                let wrapped = (i64::from(current) - i64::from(low) + delta).rem_euclid(span);
                u32::try_from(wrapped).map_or(low, |offset| low + offset)
            }
        };
        self.store(segment, Some(next));
    }

    fn type_digit(&mut self, digit: u8) {
        let Some(segment) = self.focused_segment() else {
            return;
        };
        if digit > 9 || segment == Segment::DayPeriod {
            return;
        }
        let (low, high) = self.bounds(segment);
        let digit = u32::from(digit);
        let (previous, count) = self.typed.unwrap_or((0, 0));
        let extended = previous * 10 + digit;
        let (value, count) = if count > 0 && extended <= high {
            (extended, count + 1)
        } else {
            (digit, 1)
        };
        self.typed = Some((value, count));
        if value < low {
            return;
        }
        self.store(segment, Some(value));
        let digits_of_max = if high >= 1000 { 4 } else { 2 };
        if value * 10 > high || count >= digits_of_max {
            self.typed = None;
            if self
                .focused
                .is_some_and(|index| index + 1 < self.segments.len())
            {
                self.reduce(SegmentAction::FocusNext);
            }
        }
    }

    pub fn reduce(&mut self, action: SegmentAction) {
        let last = self.segments.len().checked_sub(1);
        match action {
            SegmentAction::SetFocused(index) => {
                self.focused = index.filter(|&index| index < self.segments.len());
                self.typed = None;
            }
            SegmentAction::FocusNext => {
                self.focused =
                    last.map(|last| self.focused.map_or(0, |index| (index + 1).min(last)));
                self.typed = None;
            }
            SegmentAction::FocusPrevious => {
                self.focused =
                    last.map(|last| self.focused.map_or(last, |index| index.saturating_sub(1)));
                self.typed = None;
            }
            SegmentAction::Increment => self.step(1),
            SegmentAction::Decrement => self.step(-1),
            SegmentAction::Digit(digit) => self.type_digit(digit),
            SegmentAction::Clear => {
                self.typed = None;
                if let Some(segment) = self.focused_segment() {
                    self.store(segment, None);
                }
            }
        }
    }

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

#[cfg(test)]
mod tests {
    use super::*;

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
}
