macro_rules! assert_close {
    ($left:expr, $right:expr) => {{
        let (left, right) = (f64::from($left), f64::from($right));
        assert!((left - right).abs() < 1e-4, "{left} != {right}");
    }};
}

macro_rules! assert_array_close {
    ($left:expr, $right:expr) => {{
        let (left, right) = ($left, $right);
        assert!(
            left.iter()
                .zip(right)
                .all(|(a, b)| (f64::from(*a) - f64::from(b)).abs() < 1e-4),
            "{left:?} != {right:?}"
        );
    }};
}

type TestResult = Result<(), Box<dyn std::error::Error>>;
type Laid = (contixion_layout::Tree, Vec<contixion_layout::LayoutRect>);

use contixion_core::Reducer;
use contixion_input::TextInputAction;
use contixion_widgets::tokens::{Scale, Theme};
use contixion_widgets::{
    Accordion, AccordionAction, AccordionItem, AccordionState, ActionButton, ActionButtonAction,
    ActionButtonState, Avatar, AvatarAction, AvatarSize, AvatarState, BadgeState, BadgeVariant,
    BreadcrumbItem, Breadcrumbs, BreadcrumbsAction, BreadcrumbsState, Button, ButtonAction,
    ButtonState, ButtonTreatment, Card, CardAction, CardState, Checkbox, CheckboxAction,
    CheckboxState, ColorArea, ColorAreaAction, ColorAreaState, ColorSlider, ColorSliderAction,
    ColorSliderState, ColorWheel, ColorWheelAction, ColorWheelState, Combobox, ComboboxAction,
    ComboboxState, Dialog, DialogAction, DialogState, DividerOrientation, DividerState, FieldLabel,
    FieldLabelAction, FieldLabelState, HelpText, HelpTextAction, HelpTextState, HelpTextVariant,
    IconName, Link, LinkAction, LinkState, Menu, MenuAction, MenuState, NumberField,
    NumberFieldAction, NumberFieldState, Picker, PickerAction, PickerState, Popover, PopoverAction,
    PopoverState, ProgressBar, ProgressBarAction, ProgressBarState, ProgressCircle,
    ProgressCircleAction, ProgressCircleState, Radio, RadioAction, RadioState, RangeHandle,
    RangeSlider, RangeSliderAction, RangeSliderState, Search, SearchAction, SearchState, Sidenav,
    SidenavAction, SidenavItem, SidenavState, Size, Slider, SliderAction, SliderState,
    StatusLightState, StatusLightVariant, Swatch, SwatchAction, SwatchGroup, SwatchGroupAction,
    SwatchGroupItem, SwatchGroupState, SwatchState, Switch, SwitchAction, SwitchState, TabItem,
    Table, TableAction, TableState, Tabs, TabsAction, TabsState, TextField, TextFieldAction,
    TextFieldState, Toast, ToastAction, ToastState, Tooltip, TooltipAction, TooltipState, Tray,
    TrayAction, TrayState,
};
use contixion_widgets_extras::{
    ColorField, ColorFieldAction, ColorFieldState, IconState, Overlay, OverlayAction, OverlayState,
    SplitView, SplitViewAction, SplitViewState, TopNav, TopNavAction, TopNavItem, TopNavState,
};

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

#[test]
fn text_field_reducer_and_ime() {
    let mut tf = TextField;
    let mut state = TextFieldState::new("hello");
    assert_eq!(state.role(), accesskit::Role::TextInput);
    assert_close!(state.height(Scale::Desktop), 32.0);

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
    assert_close!(state.height(Scale::Desktop), 32.0);

    search.reduce(&mut state, SearchAction::Clear);
    assert_eq!(state.input.text, "");
}

#[test]
fn number_field_reducer_and_steps() {
    let mut nf = NumberField;
    let mut state = NumberFieldState::new(Some(10.0));
    assert_eq!(state.role(), accesskit::Role::SpinButton);
    assert_close!(state.height(Scale::Desktop), 32.0);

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
    assert_close!(fl.min_height(Scale::Desktop), 24.0);

    fl_reducer.reduce(
        &mut fl,
        FieldLabelAction::SetLabel("Email Address".to_string()),
    );
    assert_eq!(fl.label.as_deref(), Some("Email Address"));

    let mut ht_reducer = HelpText;
    let mut ht =
        HelpTextState::new("Must be at least 6 characters").with_variant(HelpTextVariant::Negative);
    assert_eq!(ht.role(), accesskit::Role::Paragraph);
    assert_close!(ht.min_height(Scale::Desktop), 24.0);

    ht_reducer.reduce(
        &mut ht,
        HelpTextAction::SetVariant(HelpTextVariant::Neutral),
    );
    assert_eq!(ht.variant, HelpTextVariant::Neutral);
}

#[test]
fn overlay_and_popover_reducers() {
    let mut ov = Overlay;
    let mut state = OverlayState::new();
    assert_eq!(state.role(), accesskit::Role::Window);
    assert!(!state.open);

    ov.reduce(&mut state, OverlayAction::Open);
    assert!(state.open);

    let mut pop = Popover;
    let mut pop_state = PopoverState::new();
    assert_eq!(pop_state.role(), accesskit::Role::Group);
    assert_close!(pop_state.tip_height(Scale::Desktop), 8.0);
    assert_close!(pop_state.tip_width(Scale::Desktop), 16.0);

    pop.reduce(&mut pop_state, PopoverAction::Toggle);
    assert!(pop_state.open);
}

#[test]
fn tooltip_and_menu_reducers() {
    let mut tt = Tooltip;
    let mut tt_state = TooltipState::new("Tooltip hint");
    assert_eq!(tt_state.role(), accesskit::Role::Tooltip);
    assert_close!(tt_state.max_width(Scale::Desktop), 160.0);
    assert_close!(tt_state.tip_height(Scale::Desktop), 4.0);

    tt.reduce(&mut tt_state, TooltipAction::Open);
    assert!(tt_state.open);

    let mut menu = Menu;
    let mut menu_state = MenuState::new();
    assert_eq!(menu_state.role(), accesskit::Role::Menu);
    assert_close!(menu_state.item_height(Scale::Desktop), 32.0);

    menu.reduce(&mut menu_state, MenuAction::AddItem("Item 1".to_string()));
    menu.reduce(&mut menu_state, MenuAction::AddItem("Item 2".to_string()));
    menu.reduce(&mut menu_state, MenuAction::Select(1));
    assert_eq!(menu_state.selected_index, Some(1));
    assert!(menu_state.items.get(1).is_some_and(|item| item.selected));
}

#[test]
fn picker_and_combobox_reducers() {
    let mut pk = Picker;
    let mut pk_state = PickerState::new();
    assert_eq!(pk_state.role(), accesskit::Role::ComboBox);
    assert_close!(pk_state.height(Scale::Desktop), 32.0);

    pk.reduce(&mut pk_state, PickerAction::Select("Option1".to_string()));
    assert_eq!(pk_state.value, Some("Option1".to_string()));

    let mut cb = Combobox;
    let mut cb_state = ComboboxState::new();
    assert_eq!(cb_state.role(), accesskit::Role::ComboBox);
    assert_close!(cb_state.height(Scale::Desktop), 32.0);

    cb.reduce(&mut cb_state, ComboboxAction::SetValue("Apple".to_string()));
    assert_eq!(cb_state.value(), "Apple");
}

#[test]
fn dialog_toast_and_tray_reducers() {
    let mut dlg = Dialog;
    let mut dlg_state = DialogState::new("Confirm");
    assert_eq!(dlg_state.role(), accesskit::Role::Dialog);
    assert_close!(dlg_state.min_width(Scale::Desktop), 288.0);
    assert_close!(dlg_state.max_width(Scale::Desktop), 480.0);
    assert!(dlg_state.open);

    dlg.reduce(&mut dlg_state, DialogAction::Dismiss);
    assert!(!dlg_state.open);

    let mut toast = Toast;
    let mut toast_state = ToastState::new("Saved");
    assert_eq!(toast_state.role(), accesskit::Role::Alert);
    assert_close!(toast_state.height(Scale::Desktop), 52.0);
    assert_close!(toast_state.max_width(Scale::Desktop), 336.0);
    assert!(toast_state.open);

    toast.reduce(&mut toast_state, ToastAction::Close);
    assert!(!toast_state.open);

    let mut tray = Tray;
    let mut tray_state = TrayState::new();
    assert_eq!(tray_state.role(), accesskit::Role::Dialog);
    assert_close!(tray_state.top_to_content_area(Scale::Desktop), 4.0);
    assert!(tray_state.open);

    tray.reduce(&mut tray_state, TrayAction::Close);
    assert!(!tray_state.open);
}

#[test]
fn accordion_reducer_and_properties() {
    let mut accordion = Accordion;
    let mut state = AccordionState::new();
    state
        .items
        .push(AccordionItem::new("Section 1", "Content 1"));
    state
        .items
        .push(AccordionItem::new("Section 2", "Content 2"));

    assert_close!(state.header_height(Scale::Desktop), 32.0);
    assert_close!(state.header_height(Scale::Mobile), 40.0);
    assert_close!(state.corner_radius(Scale::Desktop), 4.0);
    assert_close!(state.divider_thickness(Scale::Desktop), 1.0);

    assert_eq!(state.open_indexes, Vec::<usize>::new());
    accordion.reduce(&mut state, AccordionAction::Toggle(0));
    assert_eq!(state.open_indexes, vec![0]);
    accordion.reduce(&mut state, AccordionAction::Toggle(1));
    assert_eq!(state.open_indexes, vec![0, 1]);
    accordion.reduce(&mut state, AccordionAction::Toggle(0));
    assert_eq!(state.open_indexes, vec![1]);
}

#[test]
fn avatar_reducer_and_dimensions() {
    let mut avatar = Avatar;
    let mut state = AvatarState::new();

    assert_close!(state.dimension(Scale::Desktop), 40.0);
    assert_close!(state.dimension(Scale::Mobile), 44.0);

    state.size = AvatarSize::N50;
    assert_close!(state.dimension(Scale::Desktop), 16.0);
    assert_close!(state.dimension(Scale::Mobile), 20.0);

    assert!(!state.is_disabled);
    avatar.reduce(&mut state, AvatarAction::SetDisabled(true));
    assert!(state.is_disabled);
}

#[test]
fn breadcrumbs_reducer_and_compact() {
    let mut bc = Breadcrumbs;
    let mut state = BreadcrumbsState::new();
    state.items.push(BreadcrumbItem::new("Home"));
    state.items.push(BreadcrumbItem::new("Library"));

    assert_close!(state.height(Scale::Desktop), 40.0);
    assert_close!(state.height(Scale::Mobile), 50.0);
    assert_close!(state.start_edge_to_text(Scale::Desktop), 9.0);

    bc.reduce(&mut state, BreadcrumbsAction::SetCompact(true));
    assert_close!(state.height(Scale::Desktop), 32.0);
    assert_close!(state.height(Scale::Mobile), 40.0);

    bc.reduce(&mut state, BreadcrumbsAction::Select(1));
    assert_eq!(state.selected_index, Some(1));
}

#[test]
fn card_reducer_and_properties() {
    let mut card = Card;
    let mut state = CardState::new("Test Card");

    assert_close!(state.min_width(Scale::Desktop), 100.0);
    assert_close!(state.corner_radius(Scale::Desktop), 4.0);
    assert_close!(state.border_width(Scale::Desktop), 1.0);

    assert!(!state.selected);
    card.reduce(&mut state, CardAction::ToggleSelected);
    assert!(state.selected);
    card.reduce(&mut state, CardAction::ToggleSelected);
    assert!(!state.selected);
}

#[test]
fn sidenav_reducer_and_selection() {
    let mut sn = Sidenav;
    let mut state = SidenavState::new();
    state.items.push(SidenavItem::new("Item 1", "val1"));
    state.items.push(SidenavItem::new("Item 2", "val2"));

    assert_close!(state.item_height(Scale::Desktop), 32.0);
    assert_close!(state.item_height(Scale::Mobile), 40.0);
    assert_close!(state.corner_radius(Scale::Desktop), 4.0);

    assert_eq!(state.selected_index, None);
    sn.reduce(&mut state, SidenavAction::Select(1));
    assert_eq!(state.selected_index, Some(1));
}

#[test]
fn split_view_reducer_and_position() {
    let mut sv = SplitView;
    let mut state = SplitViewState::new();

    assert_close!(state.border_width_200(Scale::Desktop), 2.0);
    assert_close!(state.border_width_400(Scale::Desktop), 4.0);

    assert_close!(state.position, 0.5);
    sv.reduce(&mut state, SplitViewAction::SetPosition(0.75));
    assert_close!(state.position, 0.75);

    sv.reduce(&mut state, SplitViewAction::SetPosition(1.5));
    assert_close!(state.position, 1.0);
}

#[test]
fn table_reducer_and_selection() {
    let mut table = Table;
    let mut state = TableState::new(10);

    assert_close!(state.row_height(Scale::Desktop), 40.0);
    assert_close!(state.row_height(Scale::Mobile), 50.0);
    assert_close!(state.divider_width(Scale::Desktop), 1.0);

    state.size = Size::S.into();
    assert_close!(state.row_height(Scale::Desktop), 32.0);
    state.size = Size::L.into();
    assert_close!(state.row_height(Scale::Desktop), 48.0);
    state.size = Size::XL.into();
    assert_close!(state.row_height(Scale::Desktop), 56.0);

    let selected = |state: &TableState| {
        state
            .selection
            .selected()
            .iter()
            .copied()
            .collect::<Vec<_>>()
    };
    assert_eq!(selected(&state), Vec::<usize>::new());
    table.reduce(&mut state, TableAction::SelectRow(2));
    assert_eq!(selected(&state), vec![2]);
    table.reduce(&mut state, TableAction::SelectRow(0));
    assert_eq!(selected(&state), vec![0, 2]);
    table.reduce(&mut state, TableAction::DeselectRow(2));
    assert_eq!(selected(&state), vec![0]);
    table.reduce(&mut state, TableAction::ClearSelection);
    assert_eq!(selected(&state), Vec::<usize>::new());
}

#[test]
fn tabs_reducer_and_selection() {
    let mut tabs = Tabs;
    let mut state = TabsState::new();
    state.items.push(TabItem::new("Tab 1"));
    state.items.push(TabItem::new("Tab 2"));

    assert_close!(state.item_height(Scale::Desktop), 48.0);
    assert_close!(state.item_height(Scale::Mobile), 60.0);
    assert_close!(state.indicator_thickness(Scale::Desktop), 2.0);

    state.compact = true;
    assert_close!(state.item_height(Scale::Desktop), 32.0);

    assert_eq!(state.selected_index, 0);
    tabs.reduce(&mut state, TabsAction::SelectTab(1));
    assert_eq!(state.selected_index, 1);
}

#[test]
fn top_nav_reducer_and_selection() {
    let mut tn = TopNav;
    let mut state = TopNavState::new();
    state.items.push(TopNavItem::new("Home"));
    state.items.push(TopNavItem::new("About"));

    assert_close!(state.item_height(Scale::Desktop), 48.0);
    assert_close!(state.item_height(Scale::Mobile), 60.0);
    assert_close!(state.indicator_thickness(Scale::Desktop), 2.0);

    assert_eq!(state.selected_index, None);
    tn.reduce(&mut state, TopNavAction::Select(1));
    assert_eq!(state.selected_index, Some(1));
}

#[test]
fn color_area_reducer_and_properties() {
    let mut area = ColorArea;
    let mut state = ColorAreaState::new();

    assert_close!(state.width(Scale::Desktop), 192.0);
    assert_close!(state.width(Scale::Mobile), 240.0);
    assert_close!(state.height(Scale::Desktop), 192.0);
    assert_close!(state.height(Scale::Mobile), 240.0);
    assert_close!(state.border_width(Scale::Desktop), 1.0);

    assert_close!(state.x(), 0.0);
    assert_close!(state.y(), 0.0);
    area.reduce(&mut state, ColorAreaAction::SetCoordinates(0.5, 0.75));
    assert_close!(state.x(), 0.5);
    assert_close!(state.y(), 0.75);

    area.reduce(&mut state, ColorAreaAction::SetCoordinates(1.5, -0.5));
    assert_close!(state.x(), 1.0);
    assert_close!(state.y(), 0.0);
}

#[test]
fn color_slider_reducer_and_properties() {
    let mut slider = ColorSlider;
    let mut state = ColorSliderState::new();

    assert_close!(state.track_width(Scale::Desktop), 24.0);
    assert_close!(state.track_width(Scale::Mobile), 30.0);
    assert_close!(state.border_width(Scale::Desktop), 1.0);

    assert_close!(state.value(), 0.0);
    slider.reduce(&mut state, ColorSliderAction::SetValue(0.75));
    assert_close!(state.value(), 0.75);

    slider.reduce(&mut state, ColorSliderAction::SetValue(1.5));
    assert_close!(state.value(), 1.0);
}

#[test]
fn color_wheel_reducer_and_properties() {
    let mut wheel = ColorWheel;
    let mut state = ColorWheelState::new();

    assert_close!(state.width(Scale::Desktop), 192.0);
    assert_close!(state.width(Scale::Mobile), 240.0);
    assert_close!(state.area_margin(Scale::Desktop), 12.0);

    assert_close!(state.hue(), 0.0);
    wheel.reduce(&mut state, ColorWheelAction::SetHue(180.0));
    assert_close!(state.hue(), 180.0);

    wheel.reduce(&mut state, ColorWheelAction::SetHue(400.0));
    assert_close!(state.hue(), 40.0);
}

#[test]
fn color_field_reducer_and_properties() {
    let mut field = ColorField;
    let mut state = ColorFieldState::new();

    assert_close!(state.height(Scale::Desktop), 32.0);
    assert_close!(state.height(Scale::Mobile), 40.0);
    assert_close!(state.corner_radius(Scale::Desktop), 4.0);

    assert_eq!(state.value(), "");
    field.reduce(
        &mut state,
        ColorFieldAction::SetColor("#ff0000".to_string()),
    );
    assert_eq!(state.value(), "#ff0000");
}

#[test]
fn swatch_reducer_and_properties() {
    let mut swatch = Swatch;
    let mut state = SwatchState::new([1.0, 0.0, 0.0, 1.0]);

    assert_close!(state.size_dimension(Scale::Desktop), 32.0);
    assert_close!(state.size_dimension(Scale::Mobile), 40.0);

    state.options.size = Size::S.into();
    assert_close!(state.size_dimension(Scale::Desktop), 24.0);
    state.options.size = Size::L.into();
    assert_close!(state.size_dimension(Scale::Desktop), 40.0);

    assert!(!state.is_selected);
    swatch.reduce(&mut state, SwatchAction::ToggleSelected);
    assert!(state.is_selected);
}

#[test]
fn swatch_group_reducer_and_properties() {
    let mut group = SwatchGroup;
    let mut state = SwatchGroupState::new();
    state
        .items
        .push(SwatchGroupItem::new("#ff0000", [1.0, 0.0, 0.0, 1.0]));
    state
        .items
        .push(SwatchGroupItem::new("#00ff00", [0.0, 1.0, 0.0, 1.0]));

    assert_close!(state.swatch_size(Scale::Desktop), 32.0);
    assert_close!(state.swatch_size(Scale::Mobile), 40.0);

    assert_eq!(state.selected, None);
    group.reduce(&mut state, SwatchGroupAction::Select("#00ff00".to_string()));
    assert_eq!(state.selected, Some("#00ff00".to_string()));
    group.reduce(&mut state, SwatchGroupAction::ClearSelection);
    assert_eq!(state.selected, None);
}

fn layout_of(view: &contixion_widgets::View) -> Result<Laid, contixion_layout::TreeError> {
    let measure = |run: &contixion_widgets::TextRun| {
        [
            f32::from(u16::try_from(run.text.chars().count()).unwrap_or(0)) * 8.0,
            16.0,
        ]
    };
    let tree = view.build(&measure)?.tree;
    let layout = contixion_layout::compute(&tree, [800.0, 600.0]);
    Ok((tree, layout.rects))
}

#[test]
fn focus_ring_keeps_the_widget_rect_and_covers_all_four_edges() -> TestResult {
    let views = |focused: bool| {
        let area = ColorAreaState {
            focused,
            ..ColorAreaState::new()
        };
        let slider = ColorSliderState {
            focused,
            ..ColorSliderState::new()
        };
        let wheel = ColorWheelState {
            focused,
            ..ColorWheelState::new()
        };
        [
            area.view(Theme::Light, Scale::Desktop),
            slider.view(Theme::Light, Scale::Desktop),
            wheel.view(Theme::Light, Scale::Desktop),
        ]
    };
    for (plain, focused) in views(false).iter().zip(views(true).iter()) {
        let (plain_tree, plain_rects) = layout_of(plain)?;
        let (tree, rects) = layout_of(focused)?;
        assert_eq!(tree.nodes.len(), plain_tree.nodes.len() + 1);
        assert_eq!(rects.get(..plain_rects.len()), Some(plain_rects.as_slice()));
        let root = rects.get(1).ok_or("root の矩形がありません")?;
        let ring = rects.last().ok_or("ring の矩形がありません")?;
        assert_eq!(ring, root);
    }
    Ok(())
}

#[test]
fn text_edit_places_the_caret_after_the_preedit() -> TestResult {
    use contixion_input::ImeEvent;
    let mut tf = TextField;
    let mut state = TextFieldState::new("ab");
    state.focused = true;
    tf.reduce(
        &mut state,
        TextFieldAction::Input(TextInputAction::Ime(ImeEvent::Preedit {
            text: "にほ".into(),
            cursor: Some((3, 6)),
        })),
    );
    let view = state.view(Theme::Light, Scale::Desktop);
    let (tree, rects) = layout_of(&view)?;
    let caret = 1 + state.caret_node().ok_or("caret の node が存在しません")?;
    let caret_node = tree.nodes.get(caret).ok_or("caret のノードがありません")?;
    assert_close!(caret_node.size[0], 1.5);
    let field = rects.get(1).ok_or("field の矩形がありません")?;
    let text = rects
        .get(1 + TextFieldState::text_node())
        .ok_or("text の矩形がありません")?;
    let caret_rect = rects.get(caret).ok_or("caret の矩形がありません")?;
    let typed = 8.0 * 4.0;
    assert_close!(caret_rect.x, text.x + typed);
    assert!(caret_rect.x > field.x);
    assert_eq!(caret, tree.nodes.len() - 1);
    Ok(())
}

#[test]
fn text_edit_underlines_only_the_preedit() -> TestResult {
    use contixion_input::ImeEvent;
    let mut tf = TextField;
    let mut state = TextFieldState::new("ab");
    tf.reduce(
        &mut state,
        TextFieldAction::Input(TextInputAction::Ime(ImeEvent::Preedit {
            text: "にほ".into(),
            cursor: Some((3, 6)),
        })),
    );
    let view = state.view(Theme::Light, Scale::Desktop);
    let (tree, _) = layout_of(&view)?;
    let widths: Vec<f32> = tree
        .nodes
        .iter()
        .filter(|n| n.border[0] == 0.0 && n.border[3] > 0.0)
        .map(|n| n.border[3])
        .collect();
    assert_eq!(widths, vec![1.0, 2.0]);
    Ok(())
}

#[test]
fn number_field_edits_text_with_a_caret() {
    use contixion_input::TextInputAction;
    let mut nf = NumberField;
    let mut state = NumberFieldState::new(None);
    state.focused = true;
    for text in ["1", "x", "2"] {
        nf.reduce(
            &mut state,
            NumberFieldAction::Input(TextInputAction::Insert(text.into())),
        );
    }
    assert_eq!(state.input.text, "12");
    assert_eq!(state.value, Some(12.0));
    assert!(state.caret_node().is_some());
    nf.reduce(
        &mut state,
        NumberFieldAction::Input(TextInputAction::DeleteBackward),
    );
    assert_eq!(state.value, Some(1.0));
}

#[test]
fn symbols_are_icons() -> TestResult {
    let mut cb = CheckboxState::new("a");
    cb.is_selected = true;
    let view = cb.view(Theme::Dark, Scale::Desktop);
    let contixion_widgets::Built {
        placed: texts,
        icons,
        ..
    } = view.build(&|run: &contixion_widgets::TextRun| [run.size, run.size])?;
    assert_eq!(texts.len(), 1);
    assert_eq!(icons.len(), 1);
    let icon = icons.first().ok_or("icon がありません")?;
    assert_eq!(icon.run.name, IconName::Checkmark);
    let gray = contixion_widgets::view::gray(800, Theme::Dark, Scale::Desktop);
    assert!(
        icon.run
            .color
            .iter()
            .zip(gray)
            .any(|(left, right)| (left - right).abs() > 1e-4),
        "{:?} == {gray:?}",
        icon.run.color
    );
    Ok(())
}
