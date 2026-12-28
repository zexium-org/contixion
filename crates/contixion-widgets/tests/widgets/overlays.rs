use super::*;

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
    assert_close!(state.dimension(Scale::Mobile), 50.0);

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
