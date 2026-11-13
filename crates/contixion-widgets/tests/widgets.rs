use contixion_core::Reducer;
use contixion_platform::text_input::TextInputAction;
use contixion_tokens::{Scale, Theme};
use contixion_widgets::{
    ActionButton, ActionButtonAction, ActionButtonState, BadgeState, BadgeVariant, Button,
    ButtonAction, ButtonState, ButtonTreatment, Checkbox, CheckboxAction, CheckboxState,
    DividerOrientation, DividerState, FieldLabel, FieldLabelAction, FieldLabelState, HelpText,
    HelpTextAction, HelpTextState, HelpTextVariant, IconState, Link, LinkAction, LinkState,
    NumberField, NumberFieldAction, NumberFieldState, ProgressBar, ProgressBarAction,
    ProgressBarState, ProgressCircle, ProgressCircleAction, ProgressCircleState, Radio,
    RadioAction, RadioState, Search, SearchAction, SearchState, Size, Slider, SliderAction,
    SliderState, StatusLightState, StatusLightVariant, Switch, SwitchAction, SwitchState,
    TextField, TextFieldAction, TextFieldState,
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
    pc.reduce(&mut state, ProgressCircleAction::SetValue(None));
    assert_eq!(state.value, None);
}

#[test]
fn checkbox_reducer_and_properties() {
    let mut cb = Checkbox;
    let mut state = CheckboxState::new("Accept");
    assert_eq!(state.role(), accesskit::Role::CheckBox);
    assert_eq!(state.height(Scale::Desktop), 32.0);
    assert_eq!(state.control_size(Scale::Desktop), 16.0);

    assert!(!state.checked);
    cb.reduce(&mut state, CheckboxAction::Toggle);
    assert!(state.checked);

    cb.reduce(&mut state, CheckboxAction::SetIndeterminate(true));
    assert!(state.indeterminate);
    cb.reduce(&mut state, CheckboxAction::Toggle);
    assert!(!state.indeterminate);
    assert!(state.checked);
}

#[test]
fn radio_reducer_and_properties() {
    let mut radio = Radio;
    let mut state = RadioState::new("Option A");
    assert_eq!(state.role(), accesskit::Role::RadioButton);
    assert_eq!(state.height(Scale::Desktop), 32.0);
    assert_eq!(state.control_size(Scale::Desktop), 14.0);

    assert!(!state.checked);
    radio.reduce(&mut state, RadioAction::Select);
    assert!(state.checked);
}

#[test]
fn switch_reducer_and_properties() {
    let mut sw = Switch;
    let mut state = SwitchState::new("Wi-Fi");
    assert_eq!(state.role(), accesskit::Role::Switch);
    assert_eq!(state.min_height(Scale::Desktop), 32.0);
    assert_eq!(state.control_width(Scale::Desktop), 26.0);
    assert_eq!(state.control_height(Scale::Desktop), 16.0);

    assert!(!state.checked);
    sw.reduce(&mut state, SwitchAction::Toggle);
    assert!(state.checked);
}

#[test]
fn slider_reducer_and_clamping() {
    let mut sl = Slider;
    let mut state = SliderState::new("Volume");
    assert_eq!(state.role(), accesskit::Role::Slider);
    assert_eq!(state.handle_size(Scale::Desktop), 16.0);
    assert_eq!(state.control_height(Scale::Desktop), 16.0);

    sl.reduce(&mut state, SliderAction::SetValue(50.0));
    assert_eq!(state.value, 50.0);

    sl.reduce(&mut state, SliderAction::StepUp);
    assert_eq!(state.value, 51.0);

    sl.reduce(&mut state, SliderAction::SetValue(150.0));
    assert_eq!(state.value, 100.0); // clamped to max
}

#[test]
fn text_field_reducer_and_ime() {
    let mut tf = TextField;
    let mut state = TextFieldState::new("hello");
    assert_eq!(state.role(), accesskit::Role::TextInput);
    assert_eq!(state.height(Scale::Desktop), 32.0);

    tf.reduce(
        &mut state,
        TextFieldAction::Input(TextInputAction::Insert(" world".to_string())),
    );
    assert_eq!(state.input.text, "hello world");

    state.multiline = true;
    assert_eq!(state.role(), accesskit::Role::MultilineTextInput);
}

#[test]
fn search_reducer_and_clear() {
    let mut search = Search;
    let mut state = SearchState::new("query");
    assert_eq!(state.role(), accesskit::Role::Search);
    assert_eq!(state.height(Scale::Desktop), 32.0);

    search.reduce(&mut state, SearchAction::Clear);
    assert!(state.input.text.is_empty());
}

#[test]
fn number_field_reducer_and_steps() {
    let mut nf = NumberField;
    let mut state = NumberFieldState::new(Some(10.0));
    assert_eq!(state.role(), accesskit::Role::SpinButton);
    assert_eq!(state.height(Scale::Desktop), 32.0);

    nf.reduce(&mut state, NumberFieldAction::StepUp);
    assert_eq!(state.value, Some(11.0));

    nf.reduce(&mut state, NumberFieldAction::StepDown);
    assert_eq!(state.value, Some(10.0));
}

#[test]
fn field_label_and_help_text_properties() {
    let mut fl_reducer = FieldLabel;
    let mut fl = FieldLabelState::new("Username");
    assert_eq!(fl.role(), accesskit::Role::Label);
    assert_eq!(fl.min_height(Scale::Desktop), 24.0);

    fl_reducer.reduce(
        &mut fl,
        FieldLabelAction::SetLabel("Email Address".to_string()),
    );
    assert_eq!(fl.label, "Email Address");

    let mut ht_reducer = HelpText;
    let mut ht =
        HelpTextState::new("Must be at least 6 characters").with_variant(HelpTextVariant::Negative);
    assert_eq!(ht.role(), accesskit::Role::Paragraph);
    assert_eq!(ht.min_height(Scale::Desktop), 24.0);

    ht_reducer.reduce(
        &mut ht,
        HelpTextAction::SetVariant(HelpTextVariant::Neutral),
    );
    assert_eq!(ht.variant, HelpTextVariant::Neutral);
}
