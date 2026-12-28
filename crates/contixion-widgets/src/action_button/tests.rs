use super::*;

#[test]
fn activation_toggles_selected() {
    let mut state = ActionButtonState::new();
    ActionButton.reduce(&mut state, ActionButtonAction::ToggleSelected);
    assert!(state.options.is_selected);
    ActionButton.reduce(&mut state, ActionButtonAction::ToggleSelected);
    assert!(!state.options.is_selected);
}

#[test]
fn try_with_options_rejects_hidden_label_without_icon() {
    let hidden_without_icon = ActionButtonOptions {
        hide_label: true,
        ..ActionButtonOptions::default()
    };
    assert!(
        ActionButtonState::new()
            .try_with_options(hidden_without_icon)
            .is_err()
    );
    let icon_only = ActionButtonState::new()
        .with_icon(IconName::Add)
        .with_hide_label(true);
    assert!(icon_only.options.validate().is_ok());
    assert_eq!(icon_only.options.icon, Some(IconName::Add));
}

#[test]
fn pending_ignores_activation_keeps_feedback() {
    let mut state = ActionButtonState::new();
    state.options.is_pending = true;
    ActionButton.reduce(&mut state, ActionButtonAction::ToggleSelected);
    assert!(!state.options.is_selected);
    ActionButton.reduce(&mut state, ActionButtonAction::SetHovered(true));
    assert!(state.hovered);
}

#[test]
fn hover_and_selected_colors_transition() {
    let mut state = ActionButtonState::new().with_label("Action");
    let idle = state.background_color(Theme::Light, Scale::Desktop);
    ActionButton.reduce(&mut state, ActionButtonAction::SetHovered(true));
    assert!(state.animating());
    assert_eq!(state.background_color(Theme::Light, Scale::Desktop), idle);
    ActionButton.reduce(
        &mut state,
        ActionButtonAction::Tick(Duration::from_millis(500)),
    );
    assert!(!state.animating());
    let hover = state.background_color(Theme::Light, Scale::Desktop);
    assert_ne!(hover, idle);
    // 直接代入は静止状態では即時に反映する。
    let mut direct = ActionButtonState::new().with_label("Action");
    direct.hovered = true;
    assert_eq!(direct.background_color(Theme::Light, Scale::Desktop), hover);
    // 縮小設定では即時。
    let mut reduced = ActionButtonState::new()
        .with_label("Action")
        .with_motion_preference(MotionPreference::Reduced);
    ActionButton.reduce(&mut reduced, ActionButtonAction::ToggleSelected);
    assert!(!reduced.animating());
    assert_ne!(reduced.background_color(Theme::Light, Scale::Desktop), idle);
}
