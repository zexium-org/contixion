//! `Calendar` ウィジェット (SDD `calendar` 準拠)。1〜3 か月を並べ、日または区間を選ぶ。
//!
//! `single-calendar`・`double-calendar`・`triple-calendar` は `visible_months` が 1・2・3 の `calendar` と同じ部品である
//! (SDD は 3 つを固定の旧名として残し、`calendar` の option `visibleMonths` へ統合した)。`CalendarState::single`・`double`・`triple` が対応する。
//!
//! 選択値は `CalendarValue` が唯一の保持先。`selection_mode` が `single` なら `Day`、`range` なら 1 回目の選択が `Anchor`、
//! 2 回目が `Range` (前後は入れ替える)。`Anchor` の間は、ホバー中の日までを区間として仮描画する。
//! `Previous`・`Next` は 1 か月ずつ動かす。`min_value`・`max_value` (`YYYY-MM-DD`) の外にある月へは動かない。
//! 無効 (`is_disabled`)、`min_value`・`max_value` の外、`unavailable` の日は選べない。`unavailable` の日は取り消し線で描く。
//! 今日 (`today`) は暦の依存を避けるためホストが渡す。
//! ヒット判定は `View` の `target` の `tag` を `CalendarHit::from_tag` へ渡す。月の見出し・題・補助文の
//! `target` は SDD の part (`CalendarPart`) の値で、ヒット判定の `tag` とは範囲を分ける。
//! 前後の月へのボタンは `in-field-button` (灰色の塗りと山形) で描く。`description` があれば
//! 先頭の月の下へ補助文を描き、`is_error` のときは否定色にする。

use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_design_data::components::{
    CalendarOptions, CalendarPart, CalendarSelectionMode, CalendarVisibleMonths,
};
use contixion_icons::IconName;
use contixion_input::Key;

use crate::common::{Size, token_length};
use crate::date_time::{CalendarDate, Weekday, YearMonth};
use crate::help_text::{HelpTextState, HelpTextVariant};
use crate::infield_button::{InfieldButtonKind, InfieldButtonState};
use crate::tokens::{Scale, Theme};
use crate::view::{self, View};

/// ヒット判定の `tag` の開始位置。part の値 (`CalendarPart`、小さい整数) と衝突させない。
const HIT_TAG_BASE: u32 = 1 << 24;
const PREVIOUS_TAG: u32 = HIT_TAG_BASE;
const NEXT_TAG: u32 = HIT_TAG_BASE + 1;
const DAY_TAG_BASE: u32 = HIT_TAG_BASE + 2;
const DAYS_PER_MONTH_TAG: u32 = 31;
const DAYS_PER_YEAR_TAG: u32 = 12 * DAYS_PER_MONTH_TAG;

fn day_tag(date: CalendarDate) -> u32 {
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

/// `View` の対象 (`target` の `tag`) が指す部品。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CalendarHit {
    Previous,
    Next,
    Day(CalendarDate),
}

impl CalendarHit {
    /// `Calendar` が描いた `View` の `tag` から。`Calendar` の `tag` でなければ `None`。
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

/// 選択値。不正な組 (終了だけがある、開始が終了より後) を作れない。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CalendarValue {
    #[default]
    Empty,
    Day(CalendarDate),
    /// 区間の 1 回目の選択。2 回目を待つ。
    Anchor(CalendarDate),
    Range(CalendarDate, CalendarDate),
}

fn ordered(a: CalendarDate, b: CalendarDate) -> (CalendarDate, CalendarDate) {
    if b < a { (b, a) } else { (a, b) }
}

/// 月名・曜日名・題の並び順。曜日名は日曜から。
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
    /// 「2026年 11月」の形式。
    #[must_use]
    pub fn japanese() -> Self {
        Self {
            months: [
                "1月", "2月", "3月", "4月", "5月", "6月", "7月", "8月", "9月", "10月", "11月",
                "12月",
            ]
            .map(String::from),
            weekdays: ["日", "月", "火", "水", "木", "金", "土"].map(String::from),
            year_first: true,
            year_unit: "年".to_owned(),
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

const fn month_count(visible: CalendarVisibleMonths) -> u8 {
    match visible {
        CalendarVisibleMonths::N1 => 1,
        CalendarVisibleMonths::N2 => 2,
        CalendarVisibleMonths::N3 => 3,
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct CalendarState {
    options: CalendarOptions,
    first: YearMonth,
    value: CalendarValue,
    today: Option<CalendarDate>,
    unavailable: Vec<CalendarDate>,
    week_start: Weekday,
    labels: CalendarLabels,
    hovered: Option<CalendarDate>,
    focused: Option<CalendarDate>,
}

impl Default for CalendarState {
    fn default() -> Self {
        Self::new()
    }
}

/// 日のセルの寸法。
struct Metrics {
    width: f32,
    circle: f32,
    pad: f32,
}

impl Metrics {
    fn new(scale: Scale) -> Self {
        Self {
            width: token_length("size-600", scale, 40.0),
            circle: token_length("size-500", scale, 32.0),
            pad: token_length("spacing-75", scale, 4.0),
        }
    }

    const fn height(&self) -> f32 {
        2.0_f32.mul_add(self.pad, self.circle)
    }

    const fn month_width(&self) -> f32 {
        7.0 * self.width
    }
}

/// 区間の帯。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Band {
    None,
    Start,
    Middle,
    End,
}

/// 日のセルの描画に必要な状態。
struct DayLook {
    circled: bool,
    band: Band,
    column: u8,
    today: bool,
    unavailable: bool,
    disabled: bool,
    hovered: bool,
    focused: bool,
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

    fn is_shown(&self, date: CalendarDate) -> bool {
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

    fn in_bounds(&self, date: CalendarDate) -> bool {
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

    fn page(&mut self, months: i32) {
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
    fn reveal(&mut self, date: CalendarDate) {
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

    fn pick(&mut self, date: CalendarDate) {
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
    fn span(&self) -> Option<(CalendarDate, CalendarDate)> {
        match (self.value, self.hovered) {
            (CalendarValue::Empty, _) => None,
            (CalendarValue::Day(date), _) => Some((date, date)),
            (CalendarValue::Anchor(anchor), None) => Some((anchor, anchor)),
            (CalendarValue::Anchor(anchor), Some(hovered)) => Some(ordered(anchor, hovered)),
            (CalendarValue::Range(start, end), _) => Some((start, end)),
        }
    }

    /// 焦点を受けたときの日。選択、今日、先頭の月の 1 日の順に、表示中のものを選ぶ。
    fn initial_focus(&self) -> Option<CalendarDate> {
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

    fn move_focus(&mut self, key: Key) {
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

    fn look(&self, date: CalendarDate) -> DayLook {
        let (circled, band) = match self.span() {
            Some((start, end)) if date == start && date == end => (true, Band::None),
            Some((start, _)) if date == start => (true, Band::Start),
            Some((_, end)) if date == end => (true, Band::End),
            Some((start, end)) if start < date && date < end => (false, Band::Middle),
            _ => (false, Band::None),
        };
        let selectable = self.is_selectable(date);
        DayLook {
            circled,
            band,
            column: date.weekday().column(self.week_start),
            today: self.today == Some(date),
            unavailable: self.unavailable.contains(&date),
            disabled: self.options.is_disabled || !self.in_bounds(date),
            hovered: selectable && self.hovered == Some(date),
            focused: !self.options.is_disabled && self.focused == Some(date),
        }
    }

    fn day_view(&self, date: CalendarDate, metrics: &Metrics, theme: Theme, scale: Scale) -> View {
        let look = self.look(date);
        let Metrics { width, circle, pad } = *metrics;
        let left = (width - circle) / 2.0;
        let error = self.options.is_error;
        let content = view::content_color(theme, scale, look.disabled);
        let label_color = if look.circled && !look.disabled {
            view::white(theme, scale)
        } else {
            content
        };
        let fill = match (look.circled, error, look.hovered) {
            (true, true, _) => Some(view::token_color(
                "negative-background-color-default",
                theme,
                scale,
            )),
            (true, false, true) => Some(view::token_color(
                "accent-background-color-hover",
                theme,
                scale,
            )),
            (true, false, false) => Some(view::accent_color(theme, scale)),
            (false, _, true) => Some(view::gray(100, theme, scale)),
            (false, _, false) => None,
        }
        .filter(|_| !look.disabled);
        let band_color = if error {
            view::token_color("negative-color-200", theme, scale)
        } else {
            view::gray(200, theme, scale)
        };
        let last_column = look.column == 6;
        let band = match look.band {
            Band::None => None,
            Band::Start if last_column => None,
            Band::End if look.column == 0 => None,
            Band::Start => Some((width / 2.0, width / 2.0, [0.0; 4])),
            Band::End => Some((0.0, width / 2.0, [0.0; 4])),
            Band::Middle => {
                let round = circle / 2.0;
                let leading = if look.column == 0 { round } else { 0.0 };
                let trailing = if last_column { round } else { 0.0 };
                Some((0.0, width, [leading, trailing, trailing, leading]))
            }
        };
        let dot = token_length("size-75", scale, 4.0);
        View::boxed()
            .size(width, metrics.height())
            .target(day_tag(date))
            .with_all(band.map(|(x, length, radii)| {
                View::boxed()
                    .size(length, circle)
                    .at(x, pad)
                    .radii(radii)
                    .fill(band_color)
            }))
            .with_all(fill.map(|color| view::disc(circle, color).at(left, pad)))
            .with(
                View::row()
                    .size(width, circle)
                    .at(0.0, pad)
                    .align_center()
                    .justify_center()
                    .with(View::text(
                        date.day().to_string(),
                        view::font(Size::M, scale),
                        400.0,
                        label_color,
                    )),
            )
            .with_all(look.today.then(|| {
                view::disc(dot, label_color)
                    .at((width - dot) / 2.0, dot.mul_add(-2.0, pad + circle))
            }))
            .with_all(look.unavailable.then(|| {
                let thickness = token_length("strikethrough-day-thickness", scale, 2.0);
                View::boxed()
                    .size(circle * 0.6, thickness)
                    .at(
                        circle.mul_add(-0.6, width) / 2.0,
                        pad + (circle - thickness) / 2.0,
                    )
                    .fill(label_color)
            }))
            .with_all(look.focused.then(|| {
                view::focus_ring(
                    circle,
                    circle,
                    circle / 2.0,
                    view::token_color("focus-indicator-color", theme, scale),
                )
                .at(left, pad)
            }))
    }

    /// 前後の月へのボタン。SDD の `previous-button`・`next-button` は `in-field-button` 部品なので、
    /// その灰色の塗りと山形をそのまま使う。置き場所は従来どおり日の円と同じ一辺の枠で、
    /// ヒット判定の `tag` は枠に付ける (内側の part の `tag` は消す)。
    fn nav_button(
        icon: IconName,
        (enabled, tag): (bool, u32),
        metrics: &Metrics,
        theme: Theme,
        scale: Scale,
    ) -> View {
        let side = metrics.circle;
        let mut button = InfieldButtonState::new(InfieldButtonKind::Icon(icon))
            .with_size(Size::M)
            .with_disabled(!enabled)
            .field_view(theme, scale);
        button.target = None;
        for child in &mut button.children {
            child.target = None;
        }
        View::row()
            .size(side, side)
            .align_center()
            .justify_center()
            .target(tag)
            .with(button)
    }

    /// 補助文。`description` があるときだけ、`is_error` なら否定色で描く。
    fn help_view(&self, theme: Theme, scale: Scale) -> Option<View> {
        let description = self.options.description.as_deref()?;
        let variant = if self.options.is_error {
            HelpTextVariant::Negative
        } else {
            HelpTextVariant::Neutral
        };
        let mut help = HelpTextState::new(description).with_variant(variant);
        help.options.is_disabled = self.options.is_disabled;
        Some(
            help.view(theme, scale)
                .target(CalendarPart::HelpText as u32),
        )
    }

    fn month_view(
        &self,
        month: YearMonth,
        (is_first, is_last): (bool, bool),
        theme: Theme,
        scale: Scale,
    ) -> View {
        let metrics = Metrics::new(scale);
        let font = view::font(Size::M, scale);
        let content = view::content_color(theme, scale, self.options.is_disabled);
        let spacer = || View::boxed().size(metrics.circle, metrics.circle);
        let previous = if is_first {
            Self::nav_button(
                IconName::ChevronLeft,
                (self.can_go_previous(), PREVIOUS_TAG),
                &metrics,
                theme,
                scale,
            )
        } else {
            spacer()
        };
        let next = if is_last {
            Self::nav_button(
                IconName::ChevronRight,
                (self.can_go_next(), NEXT_TAG),
                &metrics,
                theme,
                scale,
            )
        } else {
            spacer()
        };
        let header = View::row()
            .width(metrics.month_width())
            .align_center()
            .target(CalendarPart::MonthHeader as u32)
            .with(previous)
            .with(
                View::row().grow(1.0).justify_center().with(
                    View::text(
                        self.labels.title(month),
                        token_length("font-size-300", scale, 18.0),
                        700.0,
                        content,
                    )
                    .target(CalendarPart::Title as u32),
                ),
            )
            .with(next);
        let weekdays = View::row().with_all((0..7).map(|offset| {
            let weekday = Weekday::from_index(self.week_start.index() + offset);
            View::row()
                .size(metrics.width, metrics.circle)
                .align_center()
                .justify_center()
                .with(View::text(
                    self.labels.weekday(weekday),
                    font,
                    400.0,
                    content,
                ))
        }));
        let lead = month
            .date(1)
            .map_or(0, |first| first.weekday().column(self.week_start));
        let slots: Vec<Option<CalendarDate>> = (0..lead)
            .map(|_| None)
            .chain((1..=month.days()).map(|day| month.date(day)))
            .collect();
        let weeks = slots.chunks(7).map(|week| {
            View::row().with_all(week.iter().map(|slot| {
                slot.map_or_else(
                    || View::boxed().size(metrics.width, metrics.height()),
                    |date| self.day_view(date, &metrics, theme, scale),
                )
            }))
        });
        // 補助文は先頭の月の下だけに描く (SDD の `help-text` の説明)。
        let help = is_first.then(|| self.help_view(theme, scale)).flatten();
        View::column()
            .with(header)
            .with(weekdays)
            .with_all(weeks)
            .with_all(help)
    }

    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let months = self.months();
        let last = months.len().saturating_sub(1);
        let (width, height) = self.min_size(scale);
        View::row()
            .min_size(width, height)
            .gap(token_length("spacing-400", scale, 24.0))
            .with_all(months.into_iter().enumerate().map(|(index, month)| {
                self.month_view(month, (index == 0, index == last), theme, scale)
            }))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CalendarAction {
    /// 日の選択、または前後の月への移動。
    Activate(CalendarHit),
    /// ホバー中の日。表示外の日は `None` にする。
    SetHovered(Option<CalendarDate>),
    /// 先頭に表示する月を指定する。
    Show(YearMonth),
    /// 矢印: 日・週、Home・End: 週の端、PageUp・PageDown: 月、Enter・Space: 焦点の日を選ぶ。
    Key(Key),
    /// `true` は選択・今日・先頭の月の 1 日の順で焦点を置く。`false` は焦点を外す。
    SetFocused(bool),
    Clear,
    /// 補助文 (`description`)。`None` で消す。
    SetDescription(Option<String>),
    SetError(bool),
    SetDisabled(bool),
}

#[derive(Debug, Default, Clone, Copy)]
pub struct Calendar;

contixion_widgets_core::impl_interactive!(CalendarState, Calendar, CalendarAction {
    set_focused => SetFocused,
});

impl Reducer for Calendar {
    type State = CalendarState;
    type Action = CalendarAction;

    /// `is_disabled` は `SetDisabled` 以外のすべての操作を止める。
    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            CalendarAction::SetDisabled(disabled) => {
                state.options.is_disabled = disabled;
                if disabled {
                    (state.hovered, state.focused) = (None, None);
                }
            }
            _ if state.options.is_disabled => {}
            CalendarAction::SetDescription(description) => {
                state.options.description = description;
            }
            CalendarAction::SetError(error) => state.options.is_error = error,
            CalendarAction::Activate(CalendarHit::Previous) => state.page(-1),
            CalendarAction::Activate(CalendarHit::Next) => state.page(1),
            CalendarAction::Activate(CalendarHit::Day(date)) => state.pick(date),
            CalendarAction::SetHovered(date) => {
                state.hovered = date.filter(|&date| state.is_shown(date));
            }
            CalendarAction::Show(month) => state.first = month,
            CalendarAction::SetFocused(true) => {
                if state.focused.is_none() {
                    state.focused = state.initial_focus();
                }
            }
            CalendarAction::SetFocused(false) => state.focused = None,
            CalendarAction::Clear => state.value = CalendarValue::Empty,
            CalendarAction::Key(Key::Enter | Key::Character(' ')) => {
                if let Some(date) = state.focused {
                    state.pick(date);
                }
            }
            CalendarAction::Key(key) => state.move_focus(key),
        }
        Effect::none()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    type Ymd = (i32, u8, u8);

    fn date((year, month, day): Ymd) -> Option<CalendarDate> {
        CalendarDate::new(year, month, day)
    }

    fn month(year: i32, month: u8) -> YearMonth {
        YearMonth::new(year, month).unwrap_or(YearMonth::EPOCH)
    }

    /// 実在しない日付なら何もしない (後段の検査が失敗する)。
    fn act(state: &mut CalendarState, make: impl FnOnce(CalendarDate) -> CalendarAction, ymd: Ymd) {
        if let Some(date) = date(ymd) {
            Calendar.reduce(state, make(date));
        }
    }

    fn click(state: &mut CalendarState, ymd: Ymd) {
        act(
            state,
            |date| CalendarAction::Activate(CalendarHit::Day(date)),
            ymd,
        );
    }

    fn hover(state: &mut CalendarState, ymd: Ymd) {
        act(state, |date| CalendarAction::SetHovered(Some(date)), ymd);
    }

    /// 実在しない日付なら状態を変えない (後段の検査が失敗する)。
    fn today(state: CalendarState, ymd: Ymd) -> CalendarState {
        match date(ymd) {
            Some(today) => state.with_today(today),
            None => state,
        }
    }

    fn range_state() -> CalendarState {
        CalendarState::single()
            .with_month(month(2026, 11))
            .with_selection_mode(CalendarSelectionMode::Range)
    }

    fn tags(view: &View, out: &mut Vec<u32>) {
        out.extend(view.target);
        for child in &view.children {
            tags(child, out);
        }
    }

    fn targets(state: &CalendarState) -> Vec<u32> {
        let mut out = Vec::new();
        tags(&state.view(Theme::Light, Scale::Desktop), &mut out);
        out
    }

    #[test]
    fn visible_months_follow_variant() {
        let first = month(2026, 11);
        let months = |state: CalendarState| state.with_month(first).months();
        assert_eq!(months(CalendarState::single()), vec![first]);
        assert_eq!(
            months(CalendarState::double()),
            vec![first, month(2026, 12)]
        );
        assert_eq!(
            months(CalendarState::triple()),
            vec![first, month(2026, 12), month(2027, 1)]
        );
    }

    #[test]
    fn minimum_size_follows_variant() {
        let size = |state: CalendarState| state.min_size(Scale::Desktop);
        assert_eq!(size(CalendarState::single()), (320.0, 320.0));
        assert_eq!(size(CalendarState::double()), (616.0, 320.0));
        assert_eq!(size(CalendarState::triple()), (912.0, 320.0));
    }

    #[test]
    fn single_selection_replaces_previous_day() {
        let mut state = CalendarState::single().with_month(month(2026, 11));
        click(&mut state, (2026, 11, 3));
        click(&mut state, (2026, 11, 9));
        let expected = date((2026, 11, 9)).map(|day| (day, day));
        assert_eq!(state.selection(), expected);
    }

    #[test]
    fn range_needs_two_picks_and_orders_ends() {
        let mut state = range_state();
        click(&mut state, (2026, 11, 20));
        assert_eq!(state.selection(), None);
        click(&mut state, (2026, 11, 12));
        let expected = date((2026, 11, 12)).zip(date((2026, 11, 20)));
        assert_eq!(state.selection(), expected);
        click(&mut state, (2026, 11, 2));
        assert_eq!(state.selection(), None);
    }

    #[test]
    fn mode_change_clears_value() {
        let mut state = CalendarState::single();
        click(&mut state, (2026, 11, 3));
        let state = state.with_selection_mode(CalendarSelectionMode::Range);
        assert_eq!(state.value(), CalendarValue::Empty);
    }

    #[test]
    fn unavailable_and_out_of_bounds_days_are_not_selectable() {
        let unavailable = date((2026, 11, 10));
        let mut state = CalendarState::single()
            .with_month(month(2026, 11))
            .with_unavailable(unavailable)
            .with_bounds(date((2026, 11, 5)), date((2026, 11, 25)));
        for ymd in [(2026, 11, 10), (2026, 11, 4), (2026, 11, 26)] {
            click(&mut state, ymd);
        }
        assert_eq!(state.selection(), None);
        click(&mut state, (2026, 11, 11));
        assert!(state.selection().is_some());
    }

    #[test]
    fn disabled_ignores_everything_but_enable() {
        let mut state = CalendarState::single().with_month(month(2026, 11));
        Calendar.reduce(&mut state, CalendarAction::SetFocused(true));
        Calendar.reduce(&mut state, CalendarAction::SetDisabled(true));
        assert_eq!(state.focused(), None);
        click(&mut state, (2026, 11, 3));
        Calendar.reduce(&mut state, CalendarAction::Activate(CalendarHit::Next));
        assert_eq!(
            (state.selection(), state.first_month()),
            (None, month(2026, 11))
        );
        Calendar.reduce(&mut state, CalendarAction::SetDisabled(false));
        click(&mut state, (2026, 11, 3));
        assert!(state.selection().is_some());
    }

    #[test]
    fn paging_moves_one_month_within_bounds() {
        let mut state = CalendarState::double()
            .with_month(month(2026, 11))
            .with_bounds(date((2026, 10, 15)), date((2027, 1, 20)));
        Calendar.reduce(&mut state, CalendarAction::Activate(CalendarHit::Previous));
        assert_eq!(state.first_month(), month(2026, 10));
        assert!(!state.can_go_previous());
        Calendar.reduce(&mut state, CalendarAction::Activate(CalendarHit::Previous));
        assert_eq!(state.first_month(), month(2026, 10));
        Calendar.reduce(&mut state, CalendarAction::Activate(CalendarHit::Next));
        Calendar.reduce(&mut state, CalendarAction::Activate(CalendarHit::Next));
        assert_eq!(state.first_month(), month(2026, 12));
        assert!(!state.can_go_next());
        Calendar.reduce(&mut state, CalendarAction::Activate(CalendarHit::Next));
        assert_eq!(state.first_month(), month(2026, 12));
    }

    #[test]
    fn arrow_keys_move_focus_and_reveal_month() {
        let mut state = today(
            CalendarState::single().with_month(month(2026, 11)),
            (2026, 11, 30),
        );
        Calendar.reduce(&mut state, CalendarAction::SetFocused(true));
        assert_eq!(state.focused(), date((2026, 11, 30)));
        Calendar.reduce(&mut state, CalendarAction::Key(Key::ArrowRight));
        assert_eq!(state.focused(), date((2026, 12, 1)));
        assert_eq!(state.first_month(), month(2026, 12));
        Calendar.reduce(&mut state, CalendarAction::Key(Key::ArrowUp));
        assert_eq!(state.focused(), date((2026, 11, 24)));
        assert_eq!(state.first_month(), month(2026, 11));
    }

    #[test]
    fn home_end_and_page_keys() {
        let mut state = CalendarState::single().with_month(month(2026, 11));
        state.focused = date((2026, 11, 26));
        Calendar.reduce(&mut state, CalendarAction::Key(Key::Home));
        assert_eq!(state.focused(), date((2026, 11, 22)));
        Calendar.reduce(&mut state, CalendarAction::Key(Key::End));
        assert_eq!(state.focused(), date((2026, 11, 28)));
        Calendar.reduce(&mut state, CalendarAction::Key(Key::PageDown));
        assert_eq!(state.focused(), date((2026, 12, 28)));
        Calendar.reduce(&mut state, CalendarAction::Key(Key::PageUp));
        assert_eq!(state.focused(), date((2026, 11, 28)));
    }

    #[test]
    fn week_start_changes_home_end() {
        let mut state = CalendarState::single()
            .with_month(month(2026, 11))
            .with_week_start(Weekday::Monday);
        state.focused = date((2026, 11, 26));
        Calendar.reduce(&mut state, CalendarAction::Key(Key::Home));
        assert_eq!(state.focused(), date((2026, 11, 23)));
        Calendar.reduce(&mut state, CalendarAction::Key(Key::End));
        assert_eq!(state.focused(), date((2026, 11, 29)));
    }

    #[test]
    fn enter_and_space_pick_focused_day() {
        let mut state = CalendarState::single().with_month(month(2026, 11));
        state.focused = date((2026, 11, 8));
        Calendar.reduce(&mut state, CalendarAction::Key(Key::Enter));
        assert_eq!(
            state.selection(),
            date((2026, 11, 8)).zip(date((2026, 11, 8)))
        );
        state.focused = date((2026, 11, 9));
        Calendar.reduce(&mut state, CalendarAction::Key(Key::Character(' ')));
        assert_eq!(
            state.selection(),
            date((2026, 11, 9)).zip(date((2026, 11, 9)))
        );
    }

    #[test]
    fn hover_outside_view_is_dropped() {
        let mut state = CalendarState::single().with_month(month(2026, 11));
        hover(&mut state, (2026, 11, 8));
        assert_eq!(state.hovered(), date((2026, 11, 8)));
        hover(&mut state, (2026, 12, 8));
        assert_eq!(state.hovered(), None);
    }

    #[test]
    fn anchor_previews_span_to_hovered_day() {
        let mut state = range_state();
        click(&mut state, (2026, 11, 10));
        hover(&mut state, (2026, 11, 6));
        assert_eq!(state.span(), date((2026, 11, 6)).zip(date((2026, 11, 10))));
        assert_eq!(state.selection(), None);
    }

    #[test]
    fn tags_round_trip_through_hit() {
        for ymd in [(2026, 11, 26), (1, 1, 1), (9999, 12, 31), (2024, 2, 29)] {
            let tag = date(ymd).map(day_tag);
            assert_eq!(
                tag.and_then(CalendarHit::from_tag),
                date(ymd).map(CalendarHit::Day)
            );
        }
        assert_eq!(
            CalendarHit::from_tag(PREVIOUS_TAG),
            Some(CalendarHit::Previous)
        );
        assert_eq!(CalendarHit::from_tag(NEXT_TAG), Some(CalendarHit::Next));
        assert_eq!(CalendarHit::from_tag(u32::MAX), None);
    }

    #[test]
    fn view_has_one_target_per_day_and_two_buttons() {
        let state = CalendarState::single().with_month(month(2026, 11));
        let found = targets(&state);
        // 日 30 + 前後ボタン 2 がヒット判定の対象。ほかに見出しと題の part が 1 つずつ。
        let hits: Vec<u32> = found
            .iter()
            .copied()
            .filter(|&tag| CalendarHit::from_tag(tag).is_some())
            .collect();
        assert_eq!(hits.len(), 30 + 2);
        let mut unique = hits.clone();
        unique.sort_unstable();
        unique.dedup();
        assert_eq!(unique.len(), hits.len());
        assert_eq!(
            found
                .iter()
                .filter(|&&tag| tag == CalendarPart::MonthHeader as u32)
                .count(),
            1
        );
        assert_eq!(
            found
                .iter()
                .filter(|&&tag| tag == CalendarPart::Title as u32)
                .count(),
            1
        );
    }

    #[test]
    fn double_view_has_both_months_and_buttons_on_the_ends() {
        let state = CalendarState::double().with_month(month(2026, 11));
        let found = targets(&state);
        let hits = found
            .iter()
            .filter(|&&tag| CalendarHit::from_tag(tag).is_some())
            .count();
        assert_eq!(hits, 30 + 31 + 2);
        assert_eq!(found.iter().filter(|&&tag| tag == PREVIOUS_TAG).count(), 1);
        assert_eq!(found.iter().filter(|&&tag| tag == NEXT_TAG).count(), 1);
        // 見出しと題は月ごとにある。
        assert_eq!(
            found
                .iter()
                .filter(|&&tag| tag == CalendarPart::MonthHeader as u32)
                .count(),
            2
        );
        assert_eq!(
            found
                .iter()
                .filter(|&&tag| tag == CalendarPart::Title as u32)
                .count(),
            2
        );
    }

    fn texts(view: &View, out: &mut Vec<(String, [f32; 4])>) {
        if let Some(text) = &view.text {
            out.push((text.text.clone(), text.color));
        }
        for child in &view.children {
            texts(child, out);
        }
    }

    #[test]
    fn description_draws_help_text_under_first_month_only() {
        let state = CalendarState::double()
            .with_month(month(2026, 11))
            .with_description("Pick a day");
        assert_eq!(state.description(), Some("Pick a day"));
        let found = targets(&state);
        assert_eq!(
            found
                .iter()
                .filter(|&&tag| tag == CalendarPart::HelpText as u32)
                .count(),
            1
        );
        let mut drawn = Vec::new();
        texts(&state.view(Theme::Light, Scale::Desktop), &mut drawn);
        assert_eq!(
            drawn
                .iter()
                .filter(|(text, _)| text == "Pick a day")
                .count(),
            1
        );
        // 説明がなければ補助文は描かない。
        let bare = CalendarState::single().with_month(month(2026, 11));
        assert!(!targets(&bare).contains(&(CalendarPart::HelpText as u32)));
    }

    #[test]
    fn description_is_negative_when_error() {
        let mut state = CalendarState::single()
            .with_month(month(2026, 11))
            .with_description("Invalid");
        let color_of = |state: &CalendarState| {
            let mut drawn = Vec::new();
            texts(&state.view(Theme::Light, Scale::Desktop), &mut drawn);
            drawn
                .into_iter()
                .find(|(text, _)| text == "Invalid")
                .map(|(_, color)| color)
        };
        let neutral = color_of(&state);
        Calendar.reduce(&mut state, CalendarAction::SetError(true));
        assert!(state.is_error());
        let negative = color_of(&state);
        assert!(neutral.is_some() && negative.is_some() && neutral != negative);
        // 補助文は消せる。
        Calendar.reduce(&mut state, CalendarAction::SetDescription(None));
        assert_eq!(state.description(), None);
        assert_eq!(color_of(&state), None);
    }

    #[test]
    fn nav_buttons_have_gray_fill_and_keep_hit_tags() {
        fn fills(view: &View, out: &mut Vec<[f32; 4]>) {
            out.push(view.paint.fill);
            for child in &view.children {
                fills(child, out);
            }
        }
        let state = CalendarState::single().with_month(month(2026, 11));
        let mut drawn = Vec::new();
        fills(&state.view(Theme::Light, Scale::Desktop), &mut drawn);
        let gray = view::gray(100, Theme::Light, Scale::Desktop);
        assert_eq!(drawn.iter().filter(|&&fill| fill == gray).count(), 2);
        // part の tag はヒット判定に化けない。
        assert_eq!(CalendarHit::from_tag(CalendarPart::Title as u32), None);
        assert_eq!(
            CalendarHit::from_tag(CalendarPart::MonthHeader as u32),
            None
        );
    }

    #[test]
    fn labels_format_titles() {
        let english = CalendarLabels::default();
        assert_eq!(english.title(month(2026, 11)), "November 2026");
        assert_eq!(english.weekday(Weekday::Thursday), "T");
        let japanese = CalendarLabels::japanese();
        assert_eq!(japanese.title(month(2026, 11)), "2026年 11月");
        assert_eq!(japanese.weekday(Weekday::Sunday), "日");
    }

    #[test]
    fn role_is_grid() {
        assert_eq!(CalendarState::new().role(), Role::Grid);
    }
}
