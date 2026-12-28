use super::*;

#[test]
fn pending_rejects_activation_keeps_feedback() {
    let mut state = ButtonState::new("Save");
    assert!(state.accepts_activation());
    state.options.is_pending = true;
    assert!(!state.accepts_activation());
    Button.reduce(&mut state, ButtonAction::SetHovered(true));
    assert!(state.hovered);
}

#[test]
fn try_with_options_rejects_invalid_combinations() {
    let outline_accent = ButtonOptions {
        style: ButtonStyle::Outline,
        variant: ButtonVariant::Accent,
        ..ButtonOptions::default()
    };
    assert!(
        ButtonState::new("Save")
            .try_with_options(outline_accent)
            .is_err()
    );
    let icon_only_without_icon = ButtonOptions {
        is_label_hidden: true,
        ..ButtonOptions::default()
    };
    assert!(
        ButtonState::new("Save")
            .try_with_options(icon_only_without_icon)
            .is_err()
    );
    let icon_only = ButtonState::new("Save")
        .with_icon(IconName::Add)
        .with_label_hidden(true);
    assert!(icon_only.options.validate().is_ok());
    assert_eq!(icon_only.options.icon, Some(IconName::Add));
}

#[test]
fn disabled_rejects_activation() {
    let mut state = ButtonState::new("Save");
    state.options.is_disabled = true;
    assert!(!state.accepts_activation());
}

#[test]
fn hover_color_transitions_and_settles() {
    let mut state = ButtonState::new("Save").with_variant(ButtonVariant::Accent);
    let idle = state.background_color(Theme::Light, Scale::Desktop);
    Button.reduce(&mut state, ButtonAction::SetHovered(true));
    assert!(state.animating());
    // 遷移開始直後は元の色のまま。
    assert_eq!(state.background_color(Theme::Light, Scale::Desktop), idle);
    Button.reduce(&mut state, ButtonAction::Tick(Duration::from_millis(100)));
    let mid = state.background_color(Theme::Light, Scale::Desktop);
    assert_ne!(mid, idle);
    Button.reduce(&mut state, ButtonAction::Tick(Duration::from_millis(500)));
    assert!(!state.animating());
    let hover = state.background_color(Theme::Light, Scale::Desktop);
    assert_ne!(hover, mid);
    // 直接代入は静止状態では即時に反映する。
    let mut direct = ButtonState::new("Save").with_variant(ButtonVariant::Accent);
    direct.hovered = true;
    assert_eq!(direct.background_color(Theme::Light, Scale::Desktop), hover);
    assert!(!direct.animating());
}

#[test]
fn reduced_motion_color_is_immediate() {
    let mut state = ButtonState::new("Save")
        .with_variant(ButtonVariant::Accent)
        .with_motion_preference(MotionPreference::Reduced);
    let idle = state.background_color(Theme::Light, Scale::Desktop);
    Button.reduce(&mut state, ButtonAction::SetActive(true));
    assert!(!state.animating());
    assert_ne!(state.background_color(Theme::Light, Scale::Desktop), idle);
}
