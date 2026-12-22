//! `TimeField` ウィジェット (SDD `time-field` 準拠)。時・分・秒 (`granularity` まで) を区間ごとに入力する欄。
//!
//! `granularity` と `hourCycle` は区間の並びを決めるため、`with_granularity`・`with_hour_cycle` でだけ変える。
//! 時間帯 (`time_zone`) は `hide_time_zone` でないときだけ末尾に描く。
//! `is_read_only` は区間の値の変更 (増減・数字・消去) だけを止め、焦点の移動は通す。

use std::ops::Deref;

use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_design_data::components::{TimeFieldGranularity, TimeFieldOptions};
use contixion_icons::IconName;

use crate::common::{Size, token_length};
use crate::date_time::{HourCycle, TimeOfDay};
use crate::segmented_field::{Precision, SegmentAction, SegmentedField};
use crate::tokens::{Scale, Theme};
use crate::view::{self, FieldStyle, View};

const fn precision(granularity: TimeFieldGranularity) -> Precision {
    match granularity {
        TimeFieldGranularity::Hour => Precision::Hour,
        TimeFieldGranularity::Minute => Precision::Minute,
        TimeFieldGranularity::Second => Precision::Second,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimeFieldState {
    options: TimeFieldOptions,
    field: SegmentedField,
    pub time_zone: Option<String>,
    pub hovered: bool,
}

impl Default for TimeFieldState {
    fn default() -> Self {
        Self::new()
    }
}

impl Deref for TimeFieldState {
    type Target = TimeFieldOptions;

    fn deref(&self) -> &Self::Target {
        &self.options
    }
}

impl TimeFieldState {
    #[must_use]
    pub fn new() -> Self {
        let options = TimeFieldOptions::default();
        Self {
            field: SegmentedField::time(precision(options.granularity), HourCycle::default()),
            options,
            time_zone: None,
            hovered: false,
        }
    }

    #[must_use]
    pub fn with_granularity(mut self, granularity: TimeFieldGranularity) -> Self {
        self.options.granularity = granularity;
        self.field.relayout(SegmentedField::time(
            precision(granularity),
            self.field.cycle(),
        ));
        self
    }

    #[must_use]
    pub fn with_hour_cycle(mut self, cycle: HourCycle) -> Self {
        self.field.relayout(SegmentedField::time(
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
    pub fn with_time(mut self, time: TimeOfDay) -> Self {
        self.field.set_time(Some(time));
        self
    }

    #[must_use]
    pub const fn segments(&self) -> &SegmentedField {
        &self.field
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
        let zone = self
            .time_zone
            .as_deref()
            .filter(|_| !self.options.hide_time_zone)
            .map(|zone| View::text(zone, font, 400.0, view::subdued_color(theme, scale)));
        let alert = self.options.is_error.then(|| {
            View::icon(
                IconName::AlertTriangle,
                font * 1.2,
                view::token_color("negative-color-900", theme, scale),
            )
        });
        view::field(theme, scale, &style)
            .min_width(token_length("time-field-minimum-width", scale, 96.0))
            .with(
                self.field
                    .view(Size::M, self.options.is_disabled, theme, scale),
            )
            .with_all(zone)
            .with_all(alert)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TimeFieldAction {
    Segment(SegmentAction),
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
pub struct TimeField;

contixion_widgets_core::impl_interactive!(TimeFieldState, TimeField, TimeFieldAction {
    set_hovered => SetHovered,
    set_focused => SetFocused,
});

impl Reducer for TimeField {
    type State = TimeFieldState;
    type Action = TimeFieldAction;

    /// `is_disabled` は `SetDisabled` 以外のすべての操作を止める。
    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            TimeFieldAction::SetDisabled(disabled) => {
                state.options.is_disabled = disabled;
                if disabled {
                    state.field.reduce(SegmentAction::SetFocused(None));
                }
            }
            _ if state.options.is_disabled => {}
            TimeFieldAction::Segment(action) => {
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
            TimeFieldAction::SetTime(time) => state.field.set_time(time),
            TimeFieldAction::SetTimeZone(zone) => state.time_zone = zone,
            TimeFieldAction::SetError(error) => state.options.is_error = error,
            TimeFieldAction::SetReadOnly(read_only) => state.options.is_read_only = read_only,
            TimeFieldAction::SetHovered(hovered) => state.hovered = hovered,
            TimeFieldAction::SetFocused(true) => {
                if state.field.focused().is_none() {
                    state.field.reduce(SegmentAction::SetFocused(Some(0)));
                }
            }
            TimeFieldAction::SetFocused(false) => {
                state.field.reduce(SegmentAction::SetFocused(None));
            }
        }
        Effect::none()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_is_hour_and_minute_with_period() {
        assert_eq!(TimeFieldState::new().segments().segments().len(), 3);
    }

    #[test]
    fn twenty_four_hour_drops_period() {
        let state = TimeFieldState::new().with_hour_cycle(HourCycle::H24);
        assert_eq!(state.segments().segments().len(), 2);
    }

    #[test]
    fn typing_sets_time() {
        let mut state = TimeFieldState::new().with_hour_cycle(HourCycle::H24);
        TimeField.reduce(&mut state, TimeFieldAction::SetFocused(true));
        for digit in [0, 9, 3, 0] {
            TimeField.reduce(
                &mut state,
                TimeFieldAction::Segment(SegmentAction::Digit(digit)),
            );
        }
        assert_eq!(state.time(), TimeOfDay::new(9, 30, 0));
    }

    #[test]
    fn disabled_ignores_input() {
        let mut state = TimeFieldState::new();
        TimeField.reduce(&mut state, TimeFieldAction::SetDisabled(true));
        TimeField.reduce(
            &mut state,
            TimeFieldAction::SetTime(TimeOfDay::new(1, 0, 0)),
        );
        assert_eq!(state.time(), None);
    }

    #[test]
    fn read_only_blocks_edits_but_not_focus_movement() {
        let mut state = TimeFieldState::new()
            .with_hour_cycle(HourCycle::H24)
            .with_read_only(true);
        if let Some(time) = TimeOfDay::new(9, 30, 0) {
            state = state.with_time(time);
        }
        assert!(state.is_read_only());
        TimeField.reduce(&mut state, TimeFieldAction::SetFocused(true));
        assert_eq!(state.segments().focused(), Some(0));
        for action in [
            SegmentAction::Increment,
            SegmentAction::Decrement,
            SegmentAction::Digit(1),
            SegmentAction::Clear,
        ] {
            TimeField.reduce(&mut state, TimeFieldAction::Segment(action));
        }
        assert_eq!(state.time(), TimeOfDay::new(9, 30, 0));
        TimeField.reduce(
            &mut state,
            TimeFieldAction::Segment(SegmentAction::FocusNext),
        );
        assert_eq!(state.segments().focused(), Some(1));
        TimeField.reduce(&mut state, TimeFieldAction::SetReadOnly(false));
        assert!(!state.is_read_only());
        TimeField.reduce(
            &mut state,
            TimeFieldAction::Segment(SegmentAction::Increment),
        );
        // 焦点は分の区間にあるので分が増える。
        assert_eq!(state.time(), TimeOfDay::new(9, 31, 0));
    }
}
