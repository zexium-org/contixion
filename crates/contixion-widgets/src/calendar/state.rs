use accesskit::Role;
use contixion_design_data::components::{
    CalendarOptions, CalendarSelectionMode, CalendarVisibleMonths,
};
use contixion_input::Key;

use super::types::{CalendarLabels, CalendarValue, month_count, ordered};
use crate::common::token_length;
use crate::date_time::{CalendarDate, Weekday, YearMonth};
use crate::tokens::Scale;

#[derive(Debug, Clone, PartialEq)]
pub struct CalendarState {
    pub(super) options: CalendarOptions,
    pub(super) first: YearMonth,
    pub(super) value: CalendarValue,
    pub(super) today: Option<CalendarDate>,
    pub(super) unavailable: Vec<CalendarDate>,
    pub(super) week_start: Weekday,
    pub(super) labels: CalendarLabels,
    pub(super) hovered: Option<CalendarDate>,
    pub(super) focused: Option<CalendarDate>,
}

impl Default for CalendarState {
    fn default() -> Self {
        Self::new()
    }
}

impl CalendarState {
    #[must_use]
    pub fn new() -> Self {
        Self {
            options: CalendarOptions::default(),
            first: YearMonth::EPOCH,
            value: CalendarValue::Empty,
            today: None,
            unavailable: Vec::new(),
            week_start: Weekday::Sunday,
            labels: CalendarLabels::default(),
            hovered: None,
            focused: None,
        }
    }

    /// `single-calendar`: 1 か月。
    #[must_use]
    pub fn single() -> Self {
        Self::new().with_visible_months(CalendarVisibleMonths::N1)
    }

    /// `double-calendar`: 2 か月。
    #[must_use]
    pub fn double() -> Self {
        Self::new().with_visible_months(CalendarVisibleMonths::N2)
    }

    /// `triple-calendar`: 3 か月。
    #[must_use]
    pub fn triple() -> Self {
        Self::new().with_visible_months(CalendarVisibleMonths::N3)
    }

    #[must_use]
    pub const fn with_visible_months(mut self, visible: CalendarVisibleMonths) -> Self {
        self.options.visible_months = visible;
        self
    }

    /// 選択方式を変える。選択値は空に戻す。
    #[must_use]
    pub const fn with_selection_mode(mut self, mode: CalendarSelectionMode) -> Self {
        self.options.selection_mode = mode;
        self.value = CalendarValue::Empty;
        self
    }

    /// 先頭に表示する月。
    #[must_use]
    pub const fn with_month(mut self, month: YearMonth) -> Self {
        self.first = month;
        self
    }

    #[must_use]
    pub const fn with_date(mut self, date: CalendarDate) -> Self {
        self.value = CalendarValue::Day(date);
        self
    }

    /// 前後は入れ替える。
    #[must_use]
    pub fn with_range(mut self, a: CalendarDate, b: CalendarDate) -> Self {
        let (start, end) = ordered(a, b);
        self.value = CalendarValue::Range(start, end);
        self
    }

    #[must_use]
    pub const fn with_today(mut self, today: CalendarDate) -> Self {
        self.today = Some(today);
        self
    }

    #[must_use]
    pub fn with_unavailable(mut self, dates: impl IntoIterator<Item = CalendarDate>) -> Self {
        self.unavailable = dates.into_iter().collect();
        self
    }

    #[must_use]
    pub fn with_bounds(mut self, min: Option<CalendarDate>, max: Option<CalendarDate>) -> Self {
        self.options.min_value = min.map(CalendarDate::iso);
        self.options.max_value = max.map(CalendarDate::iso);
        self
    }

    #[must_use]
    pub const fn with_week_start(mut self, start: Weekday) -> Self {
        self.week_start = start;
        self
    }

    #[must_use]
    pub fn with_labels(mut self, labels: CalendarLabels) -> Self {
        self.labels = labels;
        self
    }

    /// 補助文 (`description`)。先頭の月の下へ描く。`is_error` のときは否定色の文になる。
    #[must_use]
    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.options.description = Some(description.into());
        self
    }

    #[must_use]
    pub fn description(&self) -> Option<&str> {
        self.options.description.as_deref()
    }

    #[must_use]
    pub const fn is_error(&self) -> bool {
        self.options.is_error
    }

    #[must_use]
    pub const fn value(&self) -> CalendarValue {
        self.value
    }

    #[must_use]
    pub const fn hovered(&self) -> Option<CalendarDate> {
        self.hovered
    }

    #[must_use]
    pub const fn focused(&self) -> Option<CalendarDate> {
        self.focused
    }

    /// 先頭に表示する月。
    #[must_use]
    pub const fn first_month(&self) -> YearMonth {
        self.first
    }

    #[must_use]
    pub const fn is_range(&self) -> bool {
        matches!(self.options.selection_mode, CalendarSelectionMode::Range)
    }

    /// 確定した選択 (開始, 終了)。`single` は (日, 日)。区間は 2 回目の選択後だけ `Some`。
    #[must_use]
    pub const fn selection(&self) -> Option<(CalendarDate, CalendarDate)> {
        match self.value {
            CalendarValue::Day(date) => Some((date, date)),
            CalendarValue::Range(start, end) => Some((start, end)),
            CalendarValue::Empty | CalendarValue::Anchor(_) => None,
        }
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::Grid
    }

    /// 表示する月の数。
    #[must_use]
    pub const fn visible_count(&self) -> u8 {
        month_count(self.options.visible_months)
    }

    /// 表示する月。左から順。
    #[must_use]
    pub fn months(&self) -> Vec<YearMonth> {
        (0..i32::from(self.visible_count()))
            .filter_map(|offset| self.first.shifted(offset))
            .collect()
    }

    fn last_month(&self) -> Option<YearMonth> {
        self.first.shifted(i32::from(self.visible_count()) - 1)
    }

    pub(super) fn is_shown(&self, date: CalendarDate) -> bool {
        self.months().contains(&YearMonth::of(date))
    }

    fn bounds(&self) -> (Option<CalendarDate>, Option<CalendarDate>) {
        (
            self.options
                .min_value
                .as_deref()
                .and_then(CalendarDate::parse_iso),
            self.options
                .max_value
                .as_deref()
                .and_then(CalendarDate::parse_iso),
        )
    }

    pub(super) fn in_bounds(&self, date: CalendarDate) -> bool {
        let (min, max) = self.bounds();
        min.is_none_or(|min| date >= min) && max.is_none_or(|max| date <= max)
    }

    #[must_use]
    pub fn is_selectable(&self, date: CalendarDate) -> bool {
        !self.options.is_disabled && self.in_bounds(date) && !self.unavailable.contains(&date)
    }

    /// 月のどこかの日が `min_value`・`max_value` の中にあるか。
    fn is_month_allowed(&self, month: YearMonth) -> bool {
        let (min, max) = self.bounds();
        max.zip(month.date(1))
            .is_none_or(|(max, first)| first <= max)
            && min
                .zip(month.date(month.days()))
                .is_none_or(|(min, last)| last >= min)
    }

    /// 前の月へ動けるか。
    #[must_use]
    pub fn can_go_previous(&self) -> bool {
        !self.options.is_disabled
            && self
                .first
                .shifted(-1)
                .is_some_and(|month| self.is_month_allowed(month))
    }

    /// 次の月へ動けるか。
    #[must_use]
    pub fn can_go_next(&self) -> bool {
        !self.options.is_disabled
            && self
                .last_month()
                .and_then(|month| month.shifted(1))
                .is_some_and(|month| self.is_month_allowed(month))
    }

    pub(super) fn page(&mut self, months: i32) {
        let allowed = if months < 0 {
            self.can_go_previous()
        } else {
            self.can_go_next()
        };
        if let Some(first) = self.first.shifted(months).filter(|_| allowed) {
            self.first = first;
        }
    }

    /// 日付が表示中の月に入るよう、先頭の月を動かす。
    pub(super) fn reveal(&mut self, date: CalendarDate) {
        if self.is_shown(date) {
            return;
        }
        let month = YearMonth::of(date);
        let first = if month < self.first {
            Some(month)
        } else {
            month.shifted(1 - i32::from(self.visible_count()))
        };
        if let Some(first) = first {
            self.first = first;
        }
    }

    pub(super) fn pick(&mut self, date: CalendarDate) {
        if !self.is_selectable(date) {
            return;
        }
        self.value = match (self.is_range(), self.value) {
            (true, CalendarValue::Anchor(anchor)) => {
                let (start, end) = ordered(anchor, date);
                CalendarValue::Range(start, end)
            }
            (true, _) => CalendarValue::Anchor(date),
            (false, _) => CalendarValue::Day(date),
        };
        self.focused = Some(date);
    }

    /// 描く区間 (開始, 終了)。`Anchor` はホバー中の日までを仮の区間にする。
    pub(super) fn span(&self) -> Option<(CalendarDate, CalendarDate)> {
        match (self.value, self.hovered) {
            (CalendarValue::Empty, _) => None,
            (CalendarValue::Day(date), _) => Some((date, date)),
            (CalendarValue::Anchor(anchor), None) => Some((anchor, anchor)),
            (CalendarValue::Anchor(anchor), Some(hovered)) => Some(ordered(anchor, hovered)),
            (CalendarValue::Range(start, end), _) => Some((start, end)),
        }
    }

    /// 焦点を受けたときの日。選択、今日、先頭の月の 1 日の順に、表示中のものを選ぶ。
    pub(super) fn initial_focus(&self) -> Option<CalendarDate> {
        let selected = match self.value {
            CalendarValue::Day(date)
            | CalendarValue::Anchor(date)
            | CalendarValue::Range(date, _) => Some(date),
            CalendarValue::Empty => None,
        };
        selected
            .into_iter()
            .chain(self.today)
            .find(|&date| self.is_shown(date))
            .or_else(|| self.first.date(1))
    }

    pub(super) fn move_focus(&mut self, key: Key) {
        let Some(from) = self.focused.or_else(|| self.initial_focus()) else {
            return;
        };
        let column = i32::from(from.weekday().column(self.week_start));
        let target = match key {
            Key::ArrowLeft => from.plus_days(-1),
            Key::ArrowRight => from.plus_days(1),
            Key::ArrowUp => from.plus_days(-7),
            Key::ArrowDown => from.plus_days(7),
            Key::Home => from.plus_days(-column),
            Key::End => from.plus_days(6 - column),
            Key::PageUp => from.plus_months(-1),
            Key::PageDown => from.plus_months(1),
            _ => None,
        };
        if let Some(date) = target {
            self.focused = Some(date);
            self.reveal(date);
        }
    }

    /// 全体の最小の幅と高さ。旧名 3 部品 (`*-calendar-popover-minimum-*`) の値。
    #[must_use]
    pub fn min_size(&self, scale: Scale) -> (f32, f32) {
        let (width, fallback) = match self.options.visible_months {
            CalendarVisibleMonths::N1 => ("single-calendar-popover-minimum-width", 320.0),
            CalendarVisibleMonths::N2 => ("double-calendar-popover-minimum-width", 616.0),
            CalendarVisibleMonths::N3 => ("triple-calendar-popover-minimum-width", 912.0),
        };
        let height = match self.options.visible_months {
            CalendarVisibleMonths::N1 => "single-calendar-popover-minimum-height",
            CalendarVisibleMonths::N2 => "double-calendar-popover-minimum-height",
            CalendarVisibleMonths::N3 => "triple-calendar-popover-minimum-height",
        };
        (
            token_length(width, scale, fallback),
            token_length(height, scale, 320.0),
        )
    }
}
