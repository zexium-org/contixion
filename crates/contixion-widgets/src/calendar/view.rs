use contixion_design_data::components::CalendarPart;
use contixion_icons::IconName;

use super::state::CalendarState;
use super::types::{NEXT_TAG, PREVIOUS_TAG, day_tag};
use crate::common::{Size, token_length};
use crate::date_time::{CalendarDate, Weekday, YearMonth};
use crate::help_text::{HelpTextState, HelpTextVariant};
use crate::infield_button::{InfieldButtonKind, InfieldButtonState};
use crate::tokens::{Scale, Theme};
use crate::view::{self, View};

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
