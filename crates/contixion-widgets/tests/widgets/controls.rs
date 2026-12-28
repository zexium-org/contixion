use super::*;

#[test]
fn button_reducer_and_layout() {
    let mut btn = Button;
    let mut state = ButtonState::new("Submit");

    assert_close!(state.height(Scale::Desktop), 32.0);
    assert_close!(state.height(Scale::Mobile), 40.0);
    assert_close!(state.corner_radius(Scale::Desktop), 16.0);
    assert_close!(state.border_width(), 2.0);

    assert!(!state.hovered);
    assert!(!state.active);

    btn.reduce(&mut state, ButtonAction::SetHovered(true));
    assert!(state.hovered);

    btn.reduce(&mut state, ButtonAction::SetActive(true));
    assert!(state.active);

    state.options.is_disabled = true;
    btn.reduce(&mut state, ButtonAction::SetActive(false));
    assert!(state.active);
    state.options.is_disabled = false;
    state.style = ButtonTreatment::Outline;
    let bg = state.background_color(Theme::Light, Scale::Desktop);
    assert_array_close!(bg, [0.0, 0.0, 0.0, 0.0]);
}

#[test]
fn action_button_reducer_and_selection() {
    let mut ab = ActionButton;
    let mut state = ActionButtonState::new().with_label("Edit");

    assert!(!state.is_selected);
    ab.reduce(&mut state, ActionButtonAction::ToggleSelected);
    assert!(state.is_selected);

    ab.reduce(&mut state, ActionButtonAction::ToggleSelected);
    assert!(!state.is_selected);
}

#[test]
fn icon_dimensions_and_roles() {
    let mut icon = IconState::new(IconName::Edit).with_size(Size::S);
    assert_close!(icon.dimension(Scale::Desktop), 16.0);
    assert_close!(icon.dimension(Scale::Mobile), 18.0);
    assert_eq!(icon.accesskit_role(), accesskit::Role::GenericContainer);

    icon = icon.with_label("Edit item");
    assert_eq!(icon.accesskit_role(), accesskit::Role::Image);
}

#[test]
fn divider_thickness_and_orientation() {
    let h = DividerState::new().with_size(Size::S);
    assert_close!(h.thickness(Scale::Desktop), 1.0);
    assert_eq!(h.orientation, DividerOrientation::Horizontal);
    assert_eq!(h.accesskit_role(), accesskit::Role::Splitter);

    let v = DividerState::vertical().with_size(Size::M);
    assert_close!(v.thickness(Scale::Desktop), 2.0);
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
    assert!(
        default_color
            .iter()
            .zip(hover_color)
            .any(|(a, b)| a.to_bits() != b.to_bits())
    );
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
    assert_close!(b.height(Scale::Desktop), 24.0);
}

#[test]
fn progress_bar_reducer_and_ratio() {
    let mut pb = ProgressBar;
    let mut state = ProgressBarState::new().with_value(0.5);

    assert_close!(state.progress_ratio(), 0.5);
    assert!(!state.is_indeterminate());

    pb.reduce(&mut state, ProgressBarAction::SetValue(Some(0.8)));
    assert_eq!(state.value, Some(0.8));
    assert_close!(state.progress_ratio(), 0.8);

    pb.reduce(&mut state, ProgressBarAction::SetValue(None));
    assert!(state.is_indeterminate());
}

#[test]
fn progress_circle_reducer() {
    let mut pc = ProgressCircle;
    let mut state = ProgressCircleState::new().with_value(0.25);

    assert_eq!(state.value, Some(0.25));
    pc.reduce(&mut state, ProgressCircleAction::SetValue(None));
    assert_eq!(state.value, None);
}

#[test]
fn checkbox_reducer_and_properties() {
    let mut cb = Checkbox;
    let mut state = CheckboxState::new("Accept");
    assert_eq!(state.role(), accesskit::Role::CheckBox);
    assert_close!(state.height(Scale::Desktop), 32.0);
    assert_close!(state.control_size(Scale::Desktop), 16.0);

    assert!(!state.is_selected);
    cb.reduce(&mut state, CheckboxAction::Toggle);
    assert!(state.is_selected);

    cb.reduce(&mut state, CheckboxAction::SetIndeterminate(true));
    assert!(state.is_indeterminate);
    cb.reduce(&mut state, CheckboxAction::Toggle);
    assert!(!state.is_indeterminate);
    assert!(!state.is_selected);
}

#[test]
fn radio_reducer_and_properties() {
    let mut radio = Radio;
    let mut state = RadioState::new("Option A");
    assert_eq!(state.role(), accesskit::Role::RadioButton);
    assert_close!(state.height(Scale::Desktop), 32.0);
    assert_close!(state.control_size(Scale::Desktop), 14.0);

    assert!(!state.is_selected);
    radio.reduce(&mut state, RadioAction::Select);
    assert!(state.is_selected);
}

#[test]
fn switch_reducer_and_properties() {
    let mut sw = Switch;
    let mut state = SwitchState::new("Wi-Fi");
    assert_eq!(state.role(), accesskit::Role::Switch);
    assert_close!(state.min_height(Scale::Desktop), 32.0);
    assert_close!(state.control_width(Scale::Desktop), 26.0);
    assert_close!(state.control_height(Scale::Desktop), 16.0);

    assert!(!state.is_selected);
    sw.reduce(&mut state, SwitchAction::Toggle);
    assert!(state.is_selected);
}

#[test]
fn slider_reducer_and_clamping() {
    let mut sl = Slider;
    let mut state = SliderState::new("Volume");
    assert_eq!(state.role(), accesskit::Role::Slider);
    assert_close!(state.handle_size(Scale::Desktop), 16.0);
    assert_close!(state.control_height(Scale::Desktop), 16.0);

    sl.reduce(&mut state, SliderAction::SetValue(50.0));
    assert_close!(state.value(), 50.0);

    sl.reduce(&mut state, SliderAction::StepUp);
    assert_close!(state.value(), 51.0);

    sl.reduce(&mut state, SliderAction::SetValue(150.0));
    assert_close!(state.value(), 100.0);
}

#[test]
fn range_slider_keeps_min_distance_and_bounds() {
    let mut rs = RangeSlider;
    let mut state = RangeSliderState::new("Range", 0.0, 100.0)
        .with_min_distance(10.0)
        .with_values(20.0, 80.0);
    assert_eq!(state.role(), accesskit::Role::Slider);
    for (action, start, end) in [
        (RangeSliderAction::SetStart(95.0), 70.0, 80.0),
        (RangeSliderAction::SetEnd(0.0), 70.0, 80.0),
        (RangeSliderAction::SetStart(-5.0), 0.0, 80.0),
        (RangeSliderAction::SetEnd(150.0), 0.0, 100.0),
        (RangeSliderAction::StepUp(RangeHandle::End), 0.0, 100.0),
        (RangeSliderAction::StepDown(RangeHandle::End), 0.0, 99.0),
    ] {
        rs.reduce(&mut state, action);
        assert_close!(state.start(), start);
        assert_close!(state.end(), end);
    }
}

#[test]
fn range_slider_press_release_and_disabled() {
    let mut rs = RangeSlider;
    let mut state = RangeSliderState::new("Range", 0.0, 100.0).with_values(20.0, 80.0);
    rs.reduce(&mut state, RangeSliderAction::Press(RangeHandle::End));
    assert_eq!(state.active, Some(RangeHandle::End));
    rs.reduce(&mut state, RangeSliderAction::SetDisabled(true));
    assert_eq!(state.active, None);
    rs.reduce(&mut state, RangeSliderAction::SetStart(50.0));
    rs.reduce(&mut state, RangeSliderAction::Press(RangeHandle::Start));
    assert_close!(state.start(), 20.0);
    assert_eq!(state.active, None);
    rs.reduce(&mut state, RangeSliderAction::SetDisabled(false));
    rs.reduce(&mut state, RangeSliderAction::Press(RangeHandle::Start));
    assert_eq!(state.active, Some(RangeHandle::Start));
    rs.reduce(&mut state, RangeSliderAction::Release);
    assert_eq!(state.active, None);
}

#[test]
fn range_slider_pointer_mapping() {
    let state = RangeSliderState::new("Range", 0.0, 100.0)
        .with_step(5.0)
        .with_values(20.0, 80.0);
    for (fraction, ratio) in [(-1.0, 0.0), (0.0, 0.0), (0.5, 0.5), (1.0, 1.0)] {
        assert_close!(state.ratio_at(fraction, Scale::Desktop), ratio);
    }
    for (ratio, value) in [(0.5, 50.0), (0.52, 50.0), (0.54, 55.0)] {
        assert_close!(state.value_at(ratio), value);
    }
    for (ratio, handle) in [
        (0.1, RangeHandle::Start),
        (0.49, RangeHandle::Start),
        (0.51, RangeHandle::End),
        (0.9, RangeHandle::End),
    ] {
        assert_eq!(state.handle_near(ratio), handle, "{ratio}");
    }
    let low = RangeSliderState::new("Range", 0.0, 100.0).with_values(0.0, 0.0);
    assert_eq!(low.handle_near(0.0), RangeHandle::End);
    let high = RangeSliderState::new("Range", 0.0, 100.0).with_values(100.0, 100.0);
    assert_eq!(high.handle_near(1.0), RangeHandle::Start);
}

#[test]
fn range_slider_view_adds_one_handle_over_slider() {
    let range = RangeSliderState::new("Range", 0.0, 100.0).with_values(20.0, 80.0);
    let slider = SliderState::new("Range");
    assert_eq!(
        range.view(Theme::Light, Scale::Desktop).node_count(),
        slider.view(Theme::Light, Scale::Desktop).node_count() + 1
    );
}

#[test]
fn range_slider_handle_nodes_expose_bounds() {
    let state = RangeSliderState::new("Range", 0.0, 100.0)
        .with_step(5.0)
        .with_min_distance(10.0)
        .with_values(20.0, 80.0);
    let start = state.handle_node(RangeHandle::Start);
    assert_eq!(start.role(), accesskit::Role::Slider);
    assert_eq!(start.label(), Some("Range (start)"));
    assert_eq!(start.numeric_value(), Some(20.0));
    assert_eq!(start.min_numeric_value(), Some(0.0));
    assert_eq!(start.max_numeric_value(), Some(70.0));
    assert_eq!(start.numeric_value_step(), Some(5.0));
    let end = state.handle_node(RangeHandle::End);
    assert_eq!(end.label(), Some("Range (end)"));
    assert_eq!(end.min_numeric_value(), Some(30.0));
    assert_eq!(end.max_numeric_value(), Some(100.0));
}
