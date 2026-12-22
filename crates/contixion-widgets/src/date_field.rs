//! `DateField` ウィジェット (SDD `date-field` 準拠)。月・日・年 (と `granularity` までの時刻) を区間ごとに入力する欄。
//!
//! `granularity` と `hourCycle` は区間の並びを決めるため、`with_granularity`・`with_hour_cycle` でだけ変える。
//! 時間帯 (`time_zone`) は時刻の区間を持ち、`hide_time_zone` でないときだけ末尾に描く。
//! `is_read_only` は区間の値の変更 (増減・数字・消去) だけを止め、焦点の移動は通す。

use std::ops::Deref;

use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_design_data::components::{DateFieldGranularity, DateFieldOptions};
use contixion_icons::IconName;

use crate::common::{Size, token_length};
use crate::date_time::{CalendarDate, HourCycle, TimeOfDay};
use crate::segmented_field::{Precision, SegmentAction, SegmentedField};
use crate::tokens::{Scale, Theme};
use crate::view::{self, FieldStyle, View};

const fn precision(granularity: DateFieldGranularity) -> Precision {
    match granularity {
        DateFieldGranularity::Day => Precision::Day,
        DateFieldGranularity::Hour => Precision::Hour,
        DateFieldGranularity::Minute => Precision::Minute,
        DateFieldGranularity::Second => Precision::Second,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DateFieldState {
    options: DateFieldOptions,
    field: SegmentedField,
    pub time_zone: Option<String>,
    pub hovered: bool,
}

impl Default for DateFieldState {
    fn default() -> Self {
        Self::new()
    }
}

impl Deref for DateFieldState {
    type Target = DateFieldOptions;

    fn deref(&self) -> &Self::Target {
        &self.options
    }
}

impl DateFieldState {
    #[must_use]
    pub fn new() -> Self {
        let options = DateFieldOptions::default();
        Self {
            field: SegmentedField::date(precision(options.granularity), HourCycle::default()),
            options,
            time_zone: None,
            hovered: false,
        }
    }

    #[must_use]
    pub fn with_granularity(mut self, granularity: DateFieldGranularity) -> Self {
        self.options.granularity = granularity;
        self.field.relayout(SegmentedField::date(
            precision(granularity),
            self.field.cycle(),
        ));
        self
    }

    #[must_use]
    pub fn with_hour_cycle(mut self, cycle: HourCycle) -> Self {
        self.field.relayout(SegmentedField::date(
            precision(self.options.granularity),
            cycle,
        ));
        self
    }

    #[must_use]
    pub fn with_time_zone(mut self, time_zone: impl Into<String>) -> Self {
        self.time_zone = Some(time_zone.into());
        self
    }

    /// 読み取り専用。区間の値の変更だけを止め、焦点の移動は通す。
    #[must_use]
    pub const fn with_read_only(mut self, read_only: bool) -> Self {
        self.options.is_read_only = read_only;
        self
    }

    #[must_use]
    pub const fn is_read_only(&self) -> bool {
        self.options.is_read_only
    }

    #[must_use]
    pub fn with_date(mut self, date: CalendarDate) -> Self {
        self.field.set_date(Some(date));
        self
    }

    #[must_use]
    pub const fn segments(&self) -> &SegmentedField {
        &self.field
    }

    #[must_use]
    pub fn date(&self) -> Option<CalendarDate> {
        self.field.date_value()
    }

    #[must_use]
    pub fn time(&self) -> Option<TimeOfDay> {
        self.field.time_value()
    }

    #[must_use]
    pub const fn focused(&self) -> bool {
        self.field.focused().is_some()
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::Group
    }

    #[must_use]
    pub fn height(&self, scale: Scale) -> f32 {
        token_length("component-height-100", scale, 32.0)
    }

    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let style = FieldStyle {
            size: Size::M,
            height: self.height(scale),
            disabled: self.options.is_disabled,
            invalid: self.options.is_error,
            quiet: false,
            hovered: self.hovered,
            focused: self.focused(),
            pill: false,
        };
        let font = view::font(Size::M, scale);
        let has_time = !matches!(self.options.granularity, DateFieldGranularity::Day);
        let zone = self
            .time_zone
            .as_deref()
            .filter(|_| has_time && !self.options.hide_time_zone)
            .map(|zone| View::text(zone, font, 400.0, view::subdued_color(theme, scale)));
        let alert = self.options.is_error.then(|| {
            View::icon(
                IconName::AlertTriangle,
                font * 1.2,
                view::token_color("negative-color-900", theme, scale),
            )
        });
        view::field(theme, scale, &style)
            .min_width(token_length("date-field-minimum-width", scale, 128.0))
            .with(
                self.field
                    .view(Size::M, self.options.is_disabled, theme, scale),
            )
            .with_all(zone)
            .with_all(alert)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DateFieldAction {
    Segment(SegmentAction),
    SetDate(Option<CalendarDate>),
    SetTime(Option<TimeOfDay>),
    SetTimeZone(Option<String>),
    SetError(bool),
    SetReadOnly(bool),
    SetDisabled(bool),
    SetHovered(bool),
    /// `true` は先頭の区間へ、`false` は焦点を外す。
    SetFocused(bool),
}

#[derive(Debug, Default, Clone, Copy)]
pub struct DateField;

contixion_widgets_core::impl_interactive!(DateFieldState, DateField, DateFieldAction {
    set_hovered => SetHovered,
    set_focused => SetFocused,
});

impl Reducer for DateField {
    type State = DateFieldState;
    type Action = DateFieldAction;

    /// `is_disabled` は `SetDisabled` 以外のすべての操作を止める。
    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            DateFieldAction::SetDisabled(disabled) => {
                state.options.is_disabled = disabled;
                if disabled {
                    state.field.reduce(SegmentAction::SetFocused(None));
                }
            }
            _ if state.options.is_disabled => {}
            DateFieldAction::Segment(action) => {
                // 読み取り専用は値の変更だけを止める。焦点の移動は通す。
                let edits = matches!(
                    action,
                    SegmentAction::Increment
                        | SegmentAction::Decrement
                        | SegmentAction::Digit(_)
                        | SegmentAction::Clear
                );
                if !(state.options.is_read_only && edits) {
                    state.field.reduce(action);
                }
            }
            DateFieldAction::SetDate(date) => state.field.set_date(date),
            DateFieldAction::SetTime(time) => state.field.set_time(time),
            DateFieldAction::SetTimeZone(zone) => state.time_zone = zone,
            DateFieldAction::SetError(error) => state.options.is_error = error,
            DateFieldAction::SetReadOnly(read_only) => state.options.is_read_only = read_only,
            DateFieldAction::SetHovered(hovered) => state.hovered = hovered,
            DateFieldAction::SetFocused(true) => {
                if state.field.focused().is_none() {
                    state.field.reduce(SegmentAction::SetFocused(Some(0)));
                }
            }
            DateFieldAction::SetFocused(false) => {
                state.field.reduce(SegmentAction::SetFocused(None));
            }
        }
        Effect::none()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state() -> DateFieldState {
        DateFieldState::new()
    }

    #[test]
    fn default_has_month_day_year() {
        assert_eq!(state().segments().segments().len(), 3);
    }

    #[test]
    fn granularity_adds_time_segments() {
        let state = state()
            .with_granularity(DateFieldGranularity::Minute)
            .with_hour_cycle(HourCycle::H24);
        assert_eq!(state.segments().segments().len(), 5);
    }

    #[test]
    fn focus_starts_at_first_segment_and_blur_clears() {
        let mut state = state();
        DateField.reduce(&mut state, DateFieldAction::SetFocused(true));
        assert_eq!(state.segments().focused(), Some(0));
        DateField.reduce(&mut state, DateFieldAction::SetFocused(false));
        assert!(!state.focused());
    }

    #[test]
    fn disabled_ignores_input_and_blurs() {
        let mut state = state();
        DateField.reduce(&mut state, DateFieldAction::SetFocused(true));
        DateField.reduce(&mut state, DateFieldAction::SetDisabled(true));
        assert!(!state.focused());
        DateField.reduce(
            &mut state,
            DateFieldAction::SetDate(CalendarDate::new(2026, 11, 25)),
        );
        assert_eq!(state.date(), None);
    }

    #[test]
    fn typing_sets_date() {
        let mut state = state();
        DateField.reduce(&mut state, DateFieldAction::SetFocused(true));
        for digit in [1, 1, 2, 5, 2, 0, 2, 6] {
            DateField.reduce(
                &mut state,
                DateFieldAction::Segment(SegmentAction::Digit(digit)),
            );
        }
        assert_eq!(state.date(), CalendarDate::new(2026, 11, 25));
    }

    #[test]
    fn read_only_blocks_edits_but_not_focus_movement() {
        let mut state = state().with_read_only(true);
        if let Some(date) = CalendarDate::new(2026, 11, 25) {
            state = state.with_date(date);
        }
        assert!(state.is_read_only());
        DateField.reduce(&mut state, DateFieldAction::SetFocused(true));
        assert_eq!(state.segments().focused(), Some(0));
        for action in [
            SegmentAction::Increment,
            SegmentAction::Decrement,
            SegmentAction::Digit(1),
            SegmentAction::Clear,
        ] {
            DateField.reduce(&mut state, DateFieldAction::Segment(action));
        }
        assert_eq!(state.date(), CalendarDate::new(2026, 11, 25));
        // 焦点の移動は通る。
        DateField.reduce(
            &mut state,
            DateFieldAction::Segment(SegmentAction::FocusNext),
        );
        assert_eq!(state.segments().focused(), Some(1));
        DateField.reduce(
            &mut state,
            DateFieldAction::Segment(SegmentAction::FocusPrevious),
        );
        assert_eq!(state.segments().focused(), Some(0));
        // 解除すれば編集できる。
        DateField.reduce(&mut state, DateFieldAction::SetReadOnly(false));
        assert!(!state.is_read_only());
        DateField.reduce(
            &mut state,
            DateFieldAction::Segment(SegmentAction::Increment),
        );
        assert_eq!(state.date(), CalendarDate::new(2026, 12, 25));
    }
}
