use contixion_core::{Effect, Reducer};
use contixion_input::Key;

use super::state::CalendarState;
use super::types::{CalendarHit, CalendarValue};
use crate::date_time::{CalendarDate, YearMonth};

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
