use super::*;

fn three() -> SteplistState {
    SteplistState::new()
        .with_step("a")
        .with_step("b")
        .with_step("c")
        .with_current(1)
}

/// `platform.tokens.json` の `legacyKey` の項目の `value` (px)。
fn platform_px(legacy_key: &str) -> Option<f32> {
    let text = include_str!("../../../../platform/extensions/tokens/platform.tokens.json");
    let needle = format!("\"legacyKey\": \"{legacy_key}\"");
    let (_, rest) = text.split_once(&needle)?;
    let (_, after_val) = rest.split_once("\"value\": \"")?;
    let (val_str, _) = after_val.split_once('"')?;
    val_str.strip_suffix("px")?.parse().ok()
}

#[test]
fn dimensions_equal_the_platform_tokens() {
    for (index, step) in ["small", "medium", "large", "extra-large"]
        .iter()
        .enumerate()
    {
        let at = |table: [f32; 4]| table.get(index).copied();
        assert_eq!(
            platform_px(&format!("steplist-visual-size-{step}")),
            at(VISUAL_SIZE)
        );
        assert_eq!(
            platform_px(&format!("steplist-step-default-width-{step}")),
            at(STEP_WIDTH)
        );
        assert_eq!(
            platform_px(&format!("steplist-step-to-track-size-{step}")),
            at(STEP_TO_TRACK)
        );
    }
}

#[test]
fn phases_follow_the_current_position() {
    let state = three();
    assert_eq!(
        [state.phase(0), state.phase(1), state.phase(2)],
        [
            StepPhase::Completed,
            StepPhase::Current,
            StepPhase::Incomplete
        ]
    );
}

#[test]
fn current_is_clamped_to_the_last_step() {
    assert_eq!(three().with_current(99).current(), 2);
    assert_eq!(SteplistState::new().with_current(5).current(), 0);
}

#[test]
fn only_completed_steps_are_selectable() {
    let mut state = three();
    Steplist.reduce(&mut state, SteplistAction::Select(2));
    assert_eq!(state.current(), 1);
    Steplist.reduce(&mut state, SteplistAction::Select(0));
    assert_eq!(state.current(), 0);
}

#[test]
fn advance_and_back_stop_at_the_ends() {
    let mut state = three();
    Steplist.reduce(&mut state, SteplistAction::Advance);
    Steplist.reduce(&mut state, SteplistAction::Advance);
    assert_eq!(state.current(), 2);
    for _ in 0..3 {
        Steplist.reduce(&mut state, SteplistAction::Back);
    }
    assert_eq!(state.current(), 0);
}

#[test]
fn focus_stays_within_reachable_steps() {
    let mut state = three();
    Steplist.reduce(&mut state, SteplistAction::SetFocused(Some(2)));
    assert_eq!(state.focused(), None);
    for _ in 0..4 {
        Steplist.reduce(&mut state, SteplistAction::FocusNext);
    }
    assert_eq!(state.focused(), Some(1));
    Steplist.reduce(&mut state, SteplistAction::FocusPrevious);
    Steplist.reduce(&mut state, SteplistAction::FocusPrevious);
    assert_eq!(state.focused(), Some(0));
}

#[test]
fn hover_is_limited_to_completed_steps() {
    let mut state = three();
    Steplist.reduce(&mut state, SteplistAction::SetHovered(Some(1)));
    assert_eq!(state.hovered, None);
    Steplist.reduce(&mut state, SteplistAction::SetHovered(Some(0)));
    assert_eq!(state.hovered, Some(0));
}

#[test]
fn disabled_ignores_everything_but_enable() {
    let mut state = three();
    Steplist.reduce(&mut state, SteplistAction::SetDisabled(true));
    Steplist.reduce(&mut state, SteplistAction::Select(0));
    Steplist.reduce(&mut state, SteplistAction::Advance);
    assert_eq!(state.current(), 1);
    Steplist.reduce(&mut state, SteplistAction::SetDisabled(false));
    Steplist.reduce(&mut state, SteplistAction::Advance);
    assert_eq!(state.current(), 2);
}

#[test]
fn last_step_has_no_track() {
    let count = |steps: usize| {
        (0..steps)
            .fold(SteplistState::new(), |state, _| state.with_step(""))
            .view(Theme::Light, Scale::Desktop)
            .node_count()
    };
    // 1 手順は step・row・visual・記号の 4 node。手順を足すと、その 4 node と前の手順の線 1 node が増える。
    assert_eq!(count(2) - count(1), 5);
}

#[test]
fn small_size_draws_no_glyph() {
    let medium = three().view(Theme::Light, Scale::Desktop).node_count();
    let small = three()
        .with_size(Size::S)
        .view(Theme::Light, Scale::Desktop)
        .node_count();
    assert!(small < medium);
}
