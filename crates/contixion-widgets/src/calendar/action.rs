use contixion_core::{Effect, Reducer};
use contixion_input::Key;

use super::state::CalendarState;
use super::types::{CalendarHit, CalendarValue};
use crate::date_time::{CalendarDate, YearMonth};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CalendarAction {
    Activate(CalendarHit),
    SetHovered(Option<CalendarDate>),
    Show(YearMonth),
    /// Arrows: day / week; Home, End: week ends; PageUp, PageDown: month; Enter, Space: select.
    Key(Key),
    /// `true` focuses the selection, today, or the first of the month, in that order.
    SetFocused(bool),
    Clear,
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

    /// `is_disabled` blocks everything but `SetDisabled`.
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
