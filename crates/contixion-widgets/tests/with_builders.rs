//! `with_*` 構築子の確認。値の保持先・丸め・同期が既存の `new` / Action と同じ規則かを見る。

use contixion_widgets::{
    AccordionItem, AccordionState, ButtonState, ButtonVariant, CheckboxState, IconName,
    ListViewState, NumberFieldState, PopoverPlacement, PopoverState, RatingState, SearchState,
    SelectionMode, Size, SliderState, SwitchState, TabItem, TabsState, TextFieldState, ToastState,
    ToastVariant, TreeRowMeta, TreeViewState,
};
use contixion_widgets_extras::{
    LevelMeterState, OverlayLayer, OverlayStackState, SplitViewState, TopNavItem, TopNavState,
};

#[test]
fn button_and_checkbox_builders() {
    let button = ButtonState::new("Save")
        .with_variant(ButtonVariant::Accent)
        .with_disabled(true)
        .with_pending(true)
        .with_icon(IconName::Checkmark)
        .with_size(Size::L);
    assert_eq!(button.label, "Save");
    assert_eq!(button.options.variant, ButtonVariant::Accent);
    assert!(button.is_disabled && button.is_pending);
    assert_eq!(button.icon, Some(IconName::Checkmark));
    assert!(!button.accepts_activation());

    let checkbox = CheckboxState::new("Agree")
        .with_selected(true)
        .with_required(true)
        .with_size(Size::S);
    assert_eq!(checkbox.label(), "Agree");
    assert!(checkbox.is_selected && checkbox.is_required);
}

#[test]
fn value_builders_clamp_like_reducers() {
    let slider = SliderState::new("Volume")
        .with_min_value(10.0)
        .with_max_value(20.0)
        .with_value(99.0);
    assert_eq!(slider.value(), 20.0);

    let rating = RatingState::new(0.0).with_value(4.6).with_emphasized(true);
    assert_eq!(rating.stars(), 5);
    assert!(rating.is_emphasized);

    let split = SplitViewState::new()
        .with_position(1.5)
        .with_resizable(false);
    assert_eq!(split.position, 1.0);
    assert!(!split.resizable);
}

#[test]
fn number_field_value_and_bounds_stay_in_sync() {
    let field = NumberFieldState::new(None)
        .with_min(0.0)
        .with_max(10.0)
        .with_value(Some(42.0))
        .with_label("Count")
        .with_step(2.0);
    assert_eq!(field.value, Some(10.0));
    assert_eq!(field.input.text, "10");
    assert_eq!(field.options.label.as_deref(), Some("Count"));
    assert_eq!(field.step, 2.0);

    // 後から付けた下限でも値と表示は範囲へ収まる。
    let field = field.with_max(30.0).with_min(20.0);
    assert_eq!(field.value, Some(20.0));
    assert_eq!(field.input.text, "20");
}

#[test]
fn text_builders_write_canonical_fields() {
    let field = TextFieldState::new("")
        .with_text("hello")
        .with_placeholder("name")
        .with_label("Name")
        .with_error_message("required")
        .with_multiline(true);
    assert_eq!(field.input.text, "hello");
    assert_eq!(field.placeholder, "name");
    assert_eq!(field.options.label.as_deref(), Some("Name"));
    assert!(field.is_error);
    assert_eq!(field.options.error_message.as_deref(), Some("required"));
    assert!(field.multiline);

    let search = SearchState::new("")
        .with_text("query")
        .with_placeholder("Search")
        .with_disabled(true);
    assert_eq!(search.input.text, "query");
    assert_eq!(search.options.placeholder.as_deref(), Some("Search"));
    assert!(search.is_disabled);
    // SDD の `value` は使わない約束は保つ。
    assert_eq!(search.options.value, None);
}

#[test]
fn item_builders_append_and_replace() {
    let accordion = AccordionState::new()
        .with_item(AccordionItem::new("a", "1"))
        .with_item(AccordionItem::new("b", "2"))
        .with_open_indexes([1, 0, 1])
        .with_disabled(false);
    assert_eq!(accordion.items.len(), 2);
    assert_eq!(accordion.open_indexes, [0, 1]);

    let tabs = TabsState::new()
        .with_items([TabItem::new("one"), TabItem::new("two")])
        .with_selected_index(1)
        .with_quiet(true);
    assert_eq!(tabs.items.len(), 2);
    assert_eq!(tabs.selected_index, 1);
    assert!(tabs.quiet);

    let nav = TopNavState::new()
        .with_item(TopNavItem::new("home"))
        .with_selected_index(0);
    assert_eq!(nav.selected_index, Some(0));
}

#[test]
fn selection_builders_keep_mode_invariants() {
    let list = ListViewState::new(3, SelectionMode::Multiple)
        .with_row_count(5)
        .with_selection_mode(SelectionMode::Single)
        .with_disabled(true);
    assert_eq!(list.row_count, 5);
    assert_eq!(list.selection.mode(), SelectionMode::Single);
    assert!(list.is_disabled);

    let tree = TreeViewState::new(SelectionMode::Single)
        .with_rows([
            TreeRowMeta {
                id: 1,
                depth: 0,
                expandable: true,
            },
            TreeRowMeta {
                id: 2,
                depth: 1,
                expandable: false,
            },
        ])
        .with_expanded([1]);
    assert_eq!(tree.rows.len(), 2);
    assert!(tree.is_expanded(1));
}

#[test]
fn overlay_and_misc_builders() {
    let popover = PopoverState::new()
        .with_open(true)
        .with_placement(PopoverPlacement::Top)
        .with_width(240.0);
    assert!(popover.open);
    assert_eq!(popover.options.placement, PopoverPlacement::Top);
    assert_eq!(popover.options.width, Some(240.0));

    let toast = ToastState::new("done")
        .with_variant(ToastVariant::Positive)
        .with_timeout(5.0)
        .with_open(false);
    assert_eq!(toast.options.text.as_deref(), Some("done"));
    assert_eq!(toast.options.variant, ToastVariant::Positive);
    assert!(!toast.open);

    let switch = SwitchState::new("Wi-Fi").with_selected(true);
    assert!(switch.is_selected);

    let stack = OverlayStackState::new()
        .with_layer(OverlayLayer {
            id: 1,
            modal: false,
        })
        .with_layer(OverlayLayer { id: 2, modal: true })
        .with_layer(OverlayLayer { id: 1, modal: true });
    // 同じ id は置き換えて最前面へ移る (`Open` と同じ規則)。
    assert_eq!(
        stack.layers(),
        [
            OverlayLayer { id: 2, modal: true },
            OverlayLayer { id: 1, modal: true },
        ]
    );

    let meter = LevelMeterState::new("out")
        .with_size(Size::L)
        .with_levels([-12.0, 10.0]);
    assert_eq!(meter.channel_count(), 2);
    assert_eq!(meter.levels().collect::<Vec<_>>(), [-12.0, 0.0]);
}
