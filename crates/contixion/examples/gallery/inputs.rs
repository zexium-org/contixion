//! フォーム・日時・選択部品の見本 (slice3)。操作可能なものはスロットでホストへ配線する。

use super::*;
use contixion::input::TextInputState;
use contixion::widgets::{
    CalendarDate, CalendarLabels, CalendarState, CheckboxGroupState, DateFieldState,
    DatePickerState, DisclosureState, FieldGroupLayout, FieldGroupState, FieldState, FormItemState,
    HourCycle, InFieldProgressCircleState, InfieldButtonKind, InfieldButtonState, Precision,
    RadioGroupState, RatingState, SegmentAction, SegmentItem, SegmentedControlState,
    SegmentedField, SelectBoxGroup, SelectBoxGroupAction, SelectBoxGroupState, SelectBoxItem,
    SelectBoxMode, SelectBoxState, TagFieldState, TagGroupState, TagsState, TimeFieldState,
    TimeOfDay, YearMonth,
};
use contixion_core::Reducer;

pub(super) struct InputSamples {
    pub(super) calendar: CalendarState,
    pub(super) date_field: DateFieldState,
    pub(super) date_picker: DatePickerState,
    pub(super) time_field: TimeFieldState,
    pub(super) segmented_field: SegmentedField,
    pub(super) checkbox_group: CheckboxGroupState,
    pub(super) radio_group: RadioGroupState,
    pub(super) rating: RatingState,
    pub(super) segmented_control: SegmentedControlState,
    pub(super) select_box: SelectBoxState,
    pub(super) select_box_group: SelectBoxGroupState,
    pub(super) tag_field: TagFieldState,
    pub(super) tags: TagsState,
    pub(super) tag_group: TagGroupState,
    pub(super) field_group: FieldGroupState,
    pub(super) form_item: FormItemState,
    pub(super) field: FieldState,
    pub(super) infield_button: InfieldButtonState,
    pub(super) in_field_progress: InFieldProgressCircleState,
    pub(super) disclosure: DisclosureState,
    pub(super) text_input: TextInputState,
}

impl InputSamples {
    pub(super) fn new() -> Self {
        let date = CalendarDate::new(2026, 12, 28).expect("valid date");
        let mut segmented_field = SegmentedField::date(Precision::Day, HourCycle::H24);
        segmented_field.set_date(Some(date));
        segmented_field.reduce(SegmentAction::SetFocused(Some(0)));

        let mut checkbox = CheckboxState::new("Email");
        checkbox.options.is_selected = true;
        let mut segmented_control = SegmentedControlState::new()
            .with_item(SegmentItem::new("day", "Day"))
            .with_item(SegmentItem::new("week", "Week"))
            .with_item(SegmentItem::new("month", "Month"));
        segmented_control.options.selected_item = Some("week".into());

        let mut select_box = SelectBoxState::new("Pro plan")
            .with_body("For teams")
            .with_illustration(IconName::Settings);
        select_box.options.multiple = true;
        select_box.options.is_selected = true;

        let mut select_box_group = SelectBoxGroupState::new(SelectBoxMode::Multiple)
            .with_item(SelectBoxItem::new("Basic").with_description("Free"))
            .with_item(SelectBoxItem::new("Pro").with_description("Paid"));
        let _ = SelectBoxGroup.reduce(&mut select_box_group, SelectBoxGroupAction::Toggle(1));

        let mut tag_field = TagFieldState::new()
            .with_label("Tags")
            .with_tag("Spectrum")
            .with_tag("Rust")
            .with_suggestion("Design")
            .with_suggestion("Desktop");
        tag_field.placeholder = "Add a tag".into();
        tag_field.input.text = "De".into();
        tag_field.input.anchor = 2;
        tag_field.input.cursor = 2;
        tag_field.open = true;

        let mut text_input = TextInputState::with_text("Selected text");
        text_input.anchor = 0;
        text_input.cursor = 8;

        Self {
            calendar: CalendarState::new()
                .with_month(YearMonth::new(2026, 12).expect("valid month"))
                .with_date(date)
                .with_today(date)
                .with_labels(CalendarLabels::japanese())
                .with_description("日付を選んでください"),
            date_field: DateFieldState::new().with_date(date),
            date_picker: DatePickerState::new()
                .with_label("Date")
                .with_date(date)
                .with_open(true),
            time_field: TimeFieldState::new()
                .with_time(TimeOfDay::new(13, 45, 0).expect("valid time")),
            segmented_field,
            checkbox_group: CheckboxGroupState::new()
                .with_label("Notifications")
                .with_item_state(checkbox)
                .with_item("Push")
                .with_item("SMS"),
            radio_group: RadioGroupState::new()
                .with_label("Plan")
                .with_item("Free")
                .with_item("Pro")
                .with_item("Team")
                .with_selected(1),
            rating: RatingState::new(3.0).with_emphasized(true),
            segmented_control,
            select_box,
            select_box_group,
            tag_field,
            tags: TagsState::new()
                .with_item("Spectrum", true)
                .with_item("Fixed", false)
                .with_item("Rust", true),
            tag_group: TagGroupState::new()
                .with_label("Categories")
                .with_description("クリックで削除")
                .with_tag("Design")
                .with_tag("Code")
                .with_action("Add"),
            field_group: FieldGroupState::new()
                .with_layout(FieldGroupLayout::Horizontal)
                .with_help_text("関連する欄をまとめます"),
            form_item: FormItemState::new(
                FieldState::new("Name")
                    .with_description("必須項目")
                    .required(),
            ),
            field: FieldState::new("Email")
                .with_description("通知先のアドレス")
                .required(),
            infield_button: InfieldButtonState::new(InfieldButtonKind::Picker),
            in_field_progress: InFieldProgressCircleState::new(Size::M),
            disclosure: DisclosureState::new("Details", "Disclosure content").with_open(true),
            text_input,
        }
    }
}

impl GalleryApp<'_> {
    /// フォーム・日時・選択 21 件 (TextInputState の併記カードを含む)。
    pub(super) fn stage_input_items(&self) -> Vec<StageItem> {
        let inputs = &self.inputs;
        let field_group = inputs.field_group.view_with(
            self.theme,
            self.scale,
            vec![
                TextFieldState::new("First").view(self.theme, self.scale),
                TextFieldState::new("Last").view(self.theme, self.scale),
            ],
        );
        let form_item = inputs.form_item.view(
            TextFieldState::new("Ada").view(self.theme, self.scale),
            self.theme,
            self.scale,
        );
        let field = inputs.field.view(
            TextFieldState::new("ada@example.com").view(self.theme, self.scale),
            self.theme,
            self.scale,
        );
        let infield = View::row()
            .gap(8.0)
            .align_center()
            .with(self.body("Picker field"))
            .with(inputs.infield_button.view(self.theme, self.scale));
        let text_input = view::text_edit(
            &inputs.text_input,
            "Placeholder",
            Size::M,
            false,
            true,
            self.theme,
            self.scale,
        );
        catalog!(
            self;
            Calendar, "Calendar", inputs.calendar => ("Value: {:?}, Month: {}-{:02}", inputs.calendar.value(), inputs.calendar.first_month().year(), inputs.calendar.first_month().month());
            DateField, "Group", inputs.date_field => ("Date: {:?}", inputs.date_field.date().map(|d| d.iso()));
            DatePicker, "Group", inputs.date_picker => ("Open: {}, Date: {:?}", inputs.date_picker.is_open(), inputs.date_picker.selection().map(|(d, _)| d.iso()));
            TimeField, "Group", inputs.time_field => ("Time: {:?}", inputs.time_field.time().map(|t| format!("{:02}:{:02}", t.hour(), t.minute())));
            SegmentedField, "Group", @view inputs.segmented_field.view(Size::M, false, self.theme, self.scale) => ("Focused: {:?}, Date: {:?}", inputs.segmented_field.focused(), inputs.segmented_field.date_value().map(|d| d.iso()));
            CheckboxGroup, "Group", inputs.checkbox_group => ("Selected: {:?}", inputs.checkbox_group.selected());
            RadioGroup, "RadioGroup", inputs.radio_group => ("Selected: {:?}", inputs.radio_group.selected());
            Rating, "Slider", inputs.rating => ("Stars: {}/5", inputs.rating.stars());
            SegmentedControl, "RadioGroup", inputs.segmented_control => ("Selected: {:?}", inputs.segmented_control.selected());
            SelectBox, "CheckBox", inputs.select_box => ("Selected: {}", inputs.select_box.options.is_selected);
            SelectBoxGroup, "Group", inputs.select_box_group => ("Selected: {:?}", inputs.select_box_group.selected());
            TagField, "ComboBox", inputs.tag_field => ("Tags: {}, Input: {}", inputs.tag_field.tags.items.len(), inputs.tag_field.input.text);
            Tags, "List", inputs.tags => ("Items: {}, クリックで削除", inputs.tags.items.len());
            TagGroup, "Group", inputs.tag_group => ("Tags: {}", inputs.tag_group.tags.items.len());
            FieldGroup, "Group", @view field_group => ("{}", "horizontal + help text");
            FormItem, "Group", @view form_item => ("Spacing: {:.0}px", inputs.form_item.spacing(self.scale));
            Field, "Group", @view field => ("{}", "label + description + required");
            InfieldButton, "Button", @view infield => ("Kind: {:?}", inputs.infield_button.icon());
            InFieldProgressCircle, "ProgressBar", inputs.in_field_progress => ("Phase: {:.2}, indeterminate", inputs.in_field_progress.phase());
            Disclosure, "DisclosureTriangle", inputs.disclosure => ("Open: {}", inputs.disclosure.is_open());
            TextInput, "TextInput", @view text_input => ("Text: {}, Selection: {}..{}", inputs.text_input.text, inputs.text_input.anchor, inputs.text_input.cursor);
        )
    }
}
