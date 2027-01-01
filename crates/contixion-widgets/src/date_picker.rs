//! `DatePicker` (SDD `date-picker`). The value is (`start`, `end`); `options.selected_date` and
//! `selected_range` are unused. The host passes the calendar `View` to `popover` while open.

use std::ops::Deref;

use accesskit::{HasPopup, Node as AccessNode, NodeId as AccessNodeId, Role};
use contixion_core::{Effect, Reducer};
use contixion_design_data::components::{
    DatePickerGranularity, DatePickerLabelPosition, DatePickerOptions, DatePickerSelectionMode,
};
use contixion_icons::IconName;

use crate::common::{Size, token_length};
use crate::date_time::{CalendarDate, HourCycle};
use crate::labelled::{Caption, labelled};
use crate::segmented_field::{Precision, SegmentAction, SegmentedField};
use crate::tokens::{Scale, Theme};
use crate::view::{self, FieldStyle, View};

const fn precision(granularity: DatePickerGranularity) -> Precision {
    match granularity {
        DatePickerGranularity::Day => Precision::Day,
        DatePickerGranularity::Hour => Precision::Hour,
        DatePickerGranularity::Minute => Precision::Minute,
        DatePickerGranularity::Second => Precision::Second,
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct DatePickerState {
    options: DatePickerOptions,
    start: SegmentedField,
    end: SegmentedField,
    pub hovered: bool,
}

impl Default for DatePickerState {
    fn default() -> Self {
        Self::new()
    }
}

impl Deref for DatePickerState {
    type Target = DatePickerOptions;

    fn deref(&self) -> &Self::Target {
        &self.options
    }
}

impl DatePickerState {
    #[must_use]
    pub fn new() -> Self {
        let options = DatePickerOptions::default();
        let layout = SegmentedField::date(precision(options.granularity), HourCycle::default());
        Self {
            start: layout.clone(),
            end: layout,
            options,
            hovered: false,
        }
    }

    #[must_use]
    pub fn with_label(mut self, label: impl Into<String>) -> Self {
        self.options.label = Some(label.into());
        self
    }

    #[must_use]
    pub fn with_granularity(mut self, granularity: DatePickerGranularity) -> Self {
        self.options.granularity = granularity;
        let layout = SegmentedField::date(precision(granularity), self.start.cycle());
        self.start.relayout(layout.clone());
        self.end.relayout(layout);
        self
    }

    #[must_use]
    pub fn with_hour_cycle(mut self, cycle: HourCycle) -> Self {
        let layout = SegmentedField::date(precision(self.options.granularity), cycle);
        self.start.relayout(layout.clone());
        self.end.relayout(layout);
        self
    }

    #[must_use]
    pub const fn with_selection_mode(mut self, mode: DatePickerSelectionMode) -> Self {
        self.options.selection_mode = mode;
        self
    }

    #[must_use]
    pub fn with_date(mut self, date: CalendarDate) -> Self {
        self.start.set_date(Some(date));
        self
    }

    #[must_use]
    pub fn with_range(mut self, start: CalendarDate, end: CalendarDate) -> Self {
        self.start.set_date(Some(start));
        self.end.set_date(Some(end));
        self
    }

    /// Disabled and read-only cannot open it, but the value is stored as given.
    #[must_use]
    pub const fn with_open(mut self, open: bool) -> Self {
        self.options.is_open = open;
        self
    }

    #[must_use]
    pub const fn is_open(&self) -> bool {
        self.options.is_open
    }

    #[must_use]
    pub const fn is_range(&self) -> bool {
        matches!(self.options.selection_mode, DatePickerSelectionMode::Range)
    }

    #[must_use]
    pub const fn start(&self) -> &SegmentedField {
        &self.start
    }

    #[must_use]
    pub const fn end(&self) -> &SegmentedField {
        &self.end
    }

    #[must_use]
    pub fn selection(&self) -> Option<(CalendarDate, CalendarDate)> {
        let start = self.start.date_value()?;
        if self.is_range() {
            Some((start, self.end.date_value()?))
        } else {
            Some((start, start))
        }
    }

    #[must_use]
    pub fn is_out_of_range(&self) -> bool {
        let min = self
            .options
            .min_value
            .as_deref()
            .and_then(CalendarDate::parse_iso);
        let max = self
            .options
            .max_value
            .as_deref()
            .and_then(CalendarDate::parse_iso);
        let dates = [
            self.start.date_value(),
            self.end.date_value().filter(|_| self.is_range()),
        ];
        let outside = dates
            .into_iter()
            .flatten()
            .any(|date| min.is_some_and(|min| date < min) || max.is_some_and(|max| date > max));
        let reversed = matches!(
            (self.start.date_value(), self.end.date_value()),
            (Some(start), Some(end)) if self.is_range() && end < start
        );
        outside || reversed
    }

    #[must_use]
    pub fn is_invalid(&self) -> bool {
        self.options.is_error || self.is_out_of_range()
    }

    #[must_use]
    pub const fn focused(&self) -> bool {
        self.start.focused().is_some() || self.end.focused().is_some()
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::Group
    }

    #[must_use]
    pub const fn aria_expanded(&self) -> bool {
        self.options.is_open
    }

    #[must_use]
    pub const fn aria_haspopup(&self) -> &'static str {
        "dialog"
    }

    #[must_use]
    pub const fn aria(&self) -> view::Aria {
        view::Aria::new(Role::Button)
            .expanded(self.aria_expanded())
            .has_popup(HasPopup::Dialog)
    }

    #[must_use]
    pub fn accesskit_node(&self, popup: Option<AccessNodeId>) -> AccessNode {
        self.aria().accesskit_node(popup)
    }

    fn step(&self) -> Size {
        Size::from(self.options.size)
    }

    #[must_use]
    pub fn height(&self, scale: Scale) -> f32 {
        let step = self.step();
        token_length(
            step.pick([
                "component-height-75",
                "component-height-100",
                "component-height-200",
                "component-height-300",
            ]),
            scale,
            step.pick([24.0, 32.0, 40.0, 48.0]),
        )
    }

    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let size = self.step();
        let disabled = self.options.is_disabled;
        let font = view::font(size, scale);
        let style = FieldStyle {
            size,
            height: self.height(scale),
            disabled,
            invalid: self.is_invalid(),
            quiet: false,
            hovered: self.hovered,
            focused: self.focused() || self.options.is_open,
            pill: false,
        };
        let ink = view::content_color(theme, scale, disabled);
        let alert = self.is_invalid().then(|| {
            View::icon(
                IconName::AlertTriangle,
                font * 1.2,
                view::token_color("negative-color-900", theme, scale),
            )
        });
        let range_end = self.is_range().then(|| {
            View::row()
                .gap(4.0)
                .align_center()
                .with(View::text("–", font, 400.0, ink))
                .with(self.end.view(size, disabled, theme, scale))
        });
        let body = view::field(theme, scale, &style)
            .min_width(token_length("date-picker-minimum-width", scale, 192.0))
            .with(self.start.view(size, disabled, theme, scale))
            .with_all(range_end)
            .with_all(alert)
            .with(View::icon(IconName::Calendar, font * 1.2, ink).aria(self.aria()));
        labelled(
            &Caption {
                label: self.options.label.as_deref(),
                hide_label: self.options.hide_label,
                side: matches!(self.options.label_position, DatePickerLabelPosition::Side),
                required: self.options.is_required,
                disabled,
                invalid: self.is_invalid(),
                size,
                description: self.options.description.as_deref(),
                error_message: self.options.error_message.as_deref(),
            },
            body,
            theme,
            scale,
        )
    }

    #[must_use]
    pub fn popover(&self, theme: Theme, scale: Scale, calendar: View) -> Option<View> {
        self.options.is_open.then(|| {
            view::surface(theme, scale)
                .aria(view::Aria::new(Role::Dialog))
                .pad_all(16.0)
                .with(calendar)
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DatePickerAction {
    Start(SegmentAction),
    End(SegmentAction),
    SetStart(Option<CalendarDate>),
    SetEnd(Option<CalendarDate>),
    SetOpen(bool),
    ToggleOpen,
    Dismiss,
    SetError(bool),
    SetReadOnly(bool),
    SetDisabled(bool),
    SetHovered(bool),
    SetFocused(bool),
}

#[derive(Debug, Default, Clone, Copy)]
pub struct DatePicker;

contixion_widgets_core::impl_interactive!(DatePickerState, DatePicker, DatePickerAction {
    set_hovered => SetHovered,
    set_focused => SetFocused,
});

impl Reducer for DatePicker {
    type State = DatePickerState;
    type Action = DatePickerAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            DatePickerAction::SetDisabled(disabled) => {
                state.options.is_disabled = disabled;
                if disabled {
                    state.options.is_open = false;
                    state.start.reduce(SegmentAction::SetFocused(None));
                    state.end.reduce(SegmentAction::SetFocused(None));
                }
            }
            _ if state.options.is_disabled => {}
            DatePickerAction::SetReadOnly(read_only) => {
                state.options.is_read_only = read_only;
                state.options.is_open &= !read_only;
            }
            DatePickerAction::SetError(error) => state.options.is_error = error,
            DatePickerAction::SetHovered(hovered) => state.hovered = hovered,
            DatePickerAction::SetFocused(true) => {
                if !state.focused() {
                    state.start.reduce(SegmentAction::SetFocused(Some(0)));
                }
            }
            DatePickerAction::SetFocused(false) => {
                state.start.reduce(SegmentAction::SetFocused(None));
                state.end.reduce(SegmentAction::SetFocused(None));
            }
            DatePickerAction::Dismiss => state.options.is_open = false,
            _ if state.options.is_read_only => {}
            DatePickerAction::Start(action) => state.start.reduce(action),
            DatePickerAction::End(action) => state.end.reduce(action),
            DatePickerAction::SetStart(date) => state.start.set_date(date),
            DatePickerAction::SetEnd(date) => state.end.set_date(date),
            DatePickerAction::SetOpen(open) => state.options.is_open = open,
            DatePickerAction::ToggleOpen => state.options.is_open = !state.options.is_open,
        }
        Effect::none()
    }
}

#[cfg(test)]
mod tests;
