use accesskit::Role;
use contixion_core::Reducer;
use contixion_design_data::components::{CalendarPart, CalendarSelectionMode};
use contixion_input::Key;

use super::state::CalendarState;
use super::types::{CalendarHit, CalendarLabels, CalendarValue, NEXT_TAG, PREVIOUS_TAG, day_tag};
use super::{Calendar, CalendarAction};
use crate::date_time::{CalendarDate, Weekday, YearMonth};
use crate::tokens::{Scale, Theme};
use crate::view::{self, View};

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
