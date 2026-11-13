use contixion_core::Reducer;
use contixion_tokens::{Scale, Theme};
use contixion_widgets::{
    ActionButton, ActionButtonAction, ActionButtonState, BadgeState, BadgeVariant, Button,
    ButtonAction, ButtonState, ButtonTreatment, DividerOrientation, DividerState, IconState, Link,
    LinkAction, LinkState, ProgressBar, ProgressBarAction, ProgressBarState, ProgressCircle,
    ProgressCircleAction, ProgressCircleState, Size, StatusLightState, StatusLightVariant,
};

#[test]
fn button_reducer_and_layout() {
    let mut btn = Button;
    let mut state = ButtonState::new("Submit");

    assert_eq!(state.height(Scale::Desktop), 32.0);
    assert_eq!(state.height(Scale::Mobile), 40.0);
    assert_eq!(state.corner_radius(Scale::Desktop), 16.0);
    assert_eq!(state.border_width(), 2.0);

    // Initial state
    assert!(!state.hovered);
    assert!(!state.active);

    // Hover
    btn.reduce(&mut state, ButtonAction::SetHovered(true));
    assert!(state.hovered);

    // Active
    btn.reduce(&mut state, ButtonAction::SetActive(true));
    assert!(state.active);

    // Disabled ignores actions
    state.disabled = true;
    btn.reduce(&mut state, ButtonAction::SetActive(false));
    assert!(state.active); // unchanged because disabled

    // Outline treatment
    state.disabled = false;
    state.treatment = ButtonTreatment::Outline;
    let bg = state.background_color(Theme::Light, Scale::Desktop);
    assert_eq!(bg, [0.0, 0.0, 0.0, 0.0]);
}

#[test]
fn action_button_reducer_and_selection() {
    let mut ab = ActionButton;
    let mut state = ActionButtonState::new().with_label("Edit");

    assert!(!state.selected);
    ab.reduce(&mut state, ActionButtonAction::ToggleSelected);
    assert!(state.selected);

    ab.reduce(&mut state, ActionButtonAction::ToggleSelected);
    assert!(!state.selected);
}

#[test]
fn icon_dimensions_and_roles() {
    let mut icon = IconState::new("edit").with_size(Size::S);
    assert_eq!(icon.dimension(Scale::Desktop), 16.0);
    assert_eq!(icon.dimension(Scale::Mobile), 18.0);
    assert_eq!(icon.accesskit_role(), accesskit::Role::GenericContainer);

    icon = icon.with_label("Edit item");
    assert_eq!(icon.accesskit_role(), accesskit::Role::Image);
}

#[test]
fn divider_thickness_and_orientation() {
    let h = DividerState::new().with_size(Size::S);
    assert_eq!(h.thickness(Scale::Desktop), 1.0);
    assert_eq!(h.orientation, DividerOrientation::Horizontal);
    assert_eq!(h.accesskit_role(), accesskit::Role::Splitter);

    let v = DividerState::vertical().with_size(Size::M);
    assert_eq!(v.thickness(Scale::Desktop), 2.0);
    assert_eq!(v.orientation, DividerOrientation::Vertical);
}

#[test]
fn link_reducer_and_colors() {
    let mut link = Link;
    let mut state = LinkState::new("Home", "/");

    let default_color = state.text_color(Theme::Light, Scale::Desktop);
    link.reduce(&mut state, LinkAction::SetHovered(true));
    assert!(state.hovered);
    let hover_color = state.text_color(Theme::Light, Scale::Desktop);
    assert_ne!(default_color, hover_color);
}

#[test]
fn status_light_properties() {
    let sl = StatusLightState::new("Online").with_variant(StatusLightVariant::Positive);
    assert_eq!(sl.accesskit_role(), accesskit::Role::Status);
    let dot_color = sl.dot_color(Theme::Light, Scale::Desktop);
    assert!(dot_color[3] > 0.0);
}

#[test]
fn badge_properties() {
    let b = BadgeState::new("New")
        .with_size(Size::S)
        .with_variant(BadgeVariant::Positive);
    assert_eq!(b.accesskit_role(), accesskit::Role::Status);
    assert_eq!(b.height(Scale::Desktop), 24.0);
}

#[test]
fn progress_bar_reducer_and_ratio() {
    let mut pb = ProgressBar;
    let mut state = ProgressBarState::new().with_value(0.5);

    assert_eq!(state.progress_ratio(), 0.5);
    assert!(!state.is_indeterminate());

    pb.reduce(&mut state, ProgressBarAction::SetValue(Some(0.8)));
    assert_eq!(state.value, Some(0.8));
    assert_eq!(state.progress_ratio(), 0.8);

    pb.reduce(&mut state, ProgressBarAction::SetValue(None));
    assert!(state.is_indeterminate());
}

#[test]
fn progress_circle_reducer() {
    let mut pc = ProgressCircle;
    let mut state = ProgressCircleState::new().with_value(0.25);

    assert_eq!(state.value, Some(0.25));
    pc.reduce(&mut state, ProgressCircleAction::SetValue(Some(0.75)));
    assert_eq!(state.value, Some(0.75));
}
