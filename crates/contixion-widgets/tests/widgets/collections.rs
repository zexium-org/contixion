use super::*;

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
        let root = rects.get(1).ok_or("no rect for root")?;
        let ring = rects.last().ok_or("no rect for ring")?;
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
            text: "\u{306b}\u{307b}".into(),
            cursor: Some((3, 6)),
        })),
    );
    let view = state.view(Theme::Light, Scale::Desktop);
    let (tree, rects) = layout_of(&view)?;
    let caret = 1 + state.caret_node().ok_or("no caret node")?;
    let caret_node = tree.nodes.get(caret).ok_or("no caret node in tree")?;
    assert_close!(caret_node.size[0], 1.5);
    let field = rects.get(1).ok_or("no rect for field")?;
    let text = rects
        .get(1 + TextFieldState::text_node())
        .ok_or("no rect for text")?;
    let caret_rect = rects.get(caret).ok_or("no rect for caret")?;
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
            text: "\u{306b}\u{307b}".into(),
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
    let icon = icons.first().ok_or("no icon")?;
    assert_eq!(icon.run.name(), Some(IconName::Checkmark));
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
