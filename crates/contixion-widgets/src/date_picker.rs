//! `DatePicker` ウィジェット (SDD `date-picker` 準拠)。日付の欄 (`DateField` と同じ区間入力) とカレンダーの開閉。
//!
//! 選択値は区間 (`start`, `end`) が持つ。`options.selected_date` と `options.selected_range` は使わない。
//! `selection_mode` が `range` のとき `end` を `start` の後ろに並べる。`min_value`・`max_value` は `YYYY-MM-DD`。
//! カレンダーは持たない。開閉は `options.is_open` が唯一の保持先で、開いている間、
//! ホストが `popover` へカレンダーの `View` を渡して面を得る。欄のボタンの押下 (`ToggleOpen`) で
//! 開閉し、`Dismiss` (Escape・外側の押下・日の選択) で閉じる。
//! `is_read_only` は編集と開閉を止め、`is_disabled` は焦点を含むすべての操作を止める。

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

    /// カレンダーの開閉 (`is_open`)。無効・読み取り専用では開けないが、ここではそのまま入れる。
    #[must_use]
    pub const fn with_open(mut self, open: bool) -> Self {
        self.options.is_open = open;
        self
    }

    /// カレンダーが開いているか。保持先は `options.is_open` だけである。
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

    /// 選択した日付。`range` では (開始, 終了) の両方がそろったときだけ `Some`。
    #[must_use]
    pub fn selection(&self) -> Option<(CalendarDate, CalendarDate)> {
        let start = self.start.date_value()?;
        if self.is_range() {
            Some((start, self.end.date_value()?))
        } else {
            Some((start, start))
        }
    }

    /// 欄の値が `min_value`・`max_value` の外、または終了が開始より前か。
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

    /// 欄のボタンの `aria-expanded` に対応するカレンダーの開閉状態。
    #[must_use]
    pub const fn aria_expanded(&self) -> bool {
        self.options.is_open
    }

    /// 欄のボタンの `aria-haspopup`。開くのはカレンダーの面 (dialog)。
    #[must_use]
    pub const fn aria_haspopup(&self) -> &'static str {
        "dialog"
    }

    /// 欄のボタン (カレンダーのアイコン) の注釈。
    #[must_use]
    pub const fn aria(&self) -> view::Aria {
        view::Aria::new(Role::Button)
            .expanded(self.aria_expanded())
            .has_popup(HasPopup::Dialog)
    }

    /// 欄のボタンの AccessKit ノード。`popup` は開いているカレンダーの面
    /// (`Role::Dialog`) の `NodeId` (`aria-controls`)。閉じているときは `None`。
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

    /// 開いているときだけ、`calendar` を載せた面を返す。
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
    /// 欄のボタンの押下。開閉を切り替える。
    ToggleOpen,
    /// Escape・外側の押下・日の選択。開いていれば閉じる。
    Dismiss,
    SetError(bool),
    SetReadOnly(bool),
    SetDisabled(bool),
    SetHovered(bool),
    /// `true` は開始の先頭の区間へ、`false` は焦点を外す。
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
mod tests {
    use super::*;

    type Ymd = (i32, u8, u8);

    fn date((year, month, day): Ymd) -> Option<CalendarDate> {
        CalendarDate::new(year, month, day)
    }

    /// 実在しない日付なら状態を変えない (後段の検査が失敗する)。
    fn on(state: &DatePickerState, ymd: Ymd) -> DatePickerState {
        date(ymd).map_or_else(|| state.clone(), |date| state.clone().with_date(date))
    }

    fn ranged(state: DatePickerState, start: Ymd, end: Ymd) -> DatePickerState {
        match (date(start), date(end)) {
            (Some(start), Some(end)) => state.with_range(start, end),
            _ => state,
        }
    }

    #[test]
    fn open_and_close() {
        let mut state = DatePickerState::new();
        DatePicker.reduce(&mut state, DatePickerAction::SetOpen(true));
        assert!(state.is_open());
        assert!(
            state
                .popover(Theme::Light, Scale::Desktop, View::empty())
                .is_some()
        );
        DatePicker.reduce(&mut state, DatePickerAction::SetOpen(false));
        assert!(
            state
                .popover(Theme::Light, Scale::Desktop, View::empty())
                .is_none()
        );
    }

    #[test]
    fn aria_wiring_reaches_view_and_accesskit_node() {
        let mut state = DatePickerState::new();
        assert_eq!(state.aria_haspopup(), "dialog");
        assert!(!state.aria_expanded());
        let node = state.accesskit_node(None);
        assert_eq!(node.role(), Role::Button);
        assert_eq!(node.is_expanded(), Some(false));
        assert_eq!(node.has_popup(), Some(HasPopup::Dialog));
        assert!(node.controls().is_empty());

        DatePicker.reduce(&mut state, DatePickerAction::SetOpen(true));
        assert!(state.aria_expanded());
        let popup = AccessNodeId(5);
        let node = state.accesskit_node(Some(popup));
        assert_eq!(node.is_expanded(), Some(true));
        assert_eq!(node.controls(), [popup]);
        let popover = state
            .popover(Theme::Light, Scale::Desktop, View::empty())
            .expect("open popover");
        assert_eq!(popover.aria.map(|a| a.role), Some(Role::Dialog));
    }

    #[test]
    fn read_only_blocks_edit_and_open_but_not_focus() {
        let mut state = DatePickerState::new();
        DatePicker.reduce(&mut state, DatePickerAction::SetReadOnly(true));
        DatePicker.reduce(&mut state, DatePickerAction::SetOpen(true));
        DatePicker.reduce(&mut state, DatePickerAction::SetStart(date((2026, 11, 25))));
        assert!(!state.is_open());
        assert_eq!(state.selection(), None);
        DatePicker.reduce(&mut state, DatePickerAction::SetFocused(true));
        assert!(state.focused());
    }

    #[test]
    fn disabled_closes_and_blurs() {
        let mut state = DatePickerState::new();
        DatePicker.reduce(&mut state, DatePickerAction::SetFocused(true));
        DatePicker.reduce(&mut state, DatePickerAction::SetOpen(true));
        DatePicker.reduce(&mut state, DatePickerAction::SetDisabled(true));
        assert!(!state.is_open() && !state.focused());
    }

    #[test]
    fn single_selection_uses_start_only() {
        let state = on(&DatePickerState::new(), (2026, 11, 25));
        let expected = date((2026, 11, 25)).map(|day| (day, day));
        assert_eq!(state.selection(), expected);
    }

    #[test]
    fn range_needs_both_ends() {
        let state = DatePickerState::new().with_selection_mode(DatePickerSelectionMode::Range);
        assert_eq!(on(&state, (2026, 11, 25)).selection(), None);
    }

    #[test]
    fn range_rejects_reversed_ends() {
        let state = DatePickerState::new().with_selection_mode(DatePickerSelectionMode::Range);
        assert!(ranged(state.clone(), (2026, 11, 25), (2026, 11, 20)).is_out_of_range());
        let ordered = ranged(state, (2026, 11, 20), (2026, 11, 25));
        assert!(!ordered.is_out_of_range());
        assert!(ordered.selection().is_some());
    }

    #[test]
    fn toggle_and_dismiss_follow_is_open() {
        let mut state = DatePickerState::new();
        assert!(!state.is_open());
        DatePicker.reduce(&mut state, DatePickerAction::ToggleOpen);
        assert!(state.is_open() && state.options.is_open);
        DatePicker.reduce(&mut state, DatePickerAction::ToggleOpen);
        assert!(!state.is_open());
        DatePicker.reduce(&mut state, DatePickerAction::SetOpen(true));
        DatePicker.reduce(&mut state, DatePickerAction::Dismiss);
        assert!(!state.is_open());
        // 閉じているときの Dismiss は何もしない。
        DatePicker.reduce(&mut state, DatePickerAction::Dismiss);
        assert!(!state.is_open());
        assert!(DatePickerState::new().with_open(true).is_open());
    }

    #[test]
    fn read_only_and_disabled_block_toggle() {
        let mut state = DatePickerState::new();
        DatePicker.reduce(&mut state, DatePickerAction::SetReadOnly(true));
        DatePicker.reduce(&mut state, DatePickerAction::ToggleOpen);
        assert!(!state.is_open());
        DatePicker.reduce(&mut state, DatePickerAction::SetReadOnly(false));
        DatePicker.reduce(&mut state, DatePickerAction::ToggleOpen);
        assert!(state.is_open());
        // 読み取り専用にすると閉じ、Dismiss は読み取り専用でも通る。
        DatePicker.reduce(&mut state, DatePickerAction::SetReadOnly(true));
        assert!(!state.is_open());
        let mut state = DatePickerState::new().with_open(true);
        DatePicker.reduce(&mut state, DatePickerAction::SetDisabled(true));
        assert!(!state.is_open());
        DatePicker.reduce(&mut state, DatePickerAction::ToggleOpen);
        assert!(!state.is_open());
    }
}
