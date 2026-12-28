//! フォーム・日時・選択部品の `Widget` 実装。項目の序数とキー操作を各 Action へ写す。

use contixion_core::Reducer;
use contixion_input::{Input, Key};

use crate::pointer::{Activatable, ItemInteractive, Ordinal, SidePress};
use crate::text_edit::TextEdit;

use crate::widgets::{
    Calendar, CalendarAction, CalendarHit, CalendarState, CheckboxGroup, CheckboxGroupAction,
    CheckboxGroupState, DateField, DateFieldAction, DateFieldState, DatePicker, DatePickerAction,
    DatePickerState, Disclosure, DisclosureAction, DisclosureState, FieldGroupState, FieldState,
    FormItemState, InFieldProgressCircleState, InfieldButton, InfieldButtonAction,
    InfieldButtonState, Interactive, RadioGroup, RadioGroupAction, RadioGroupState, Rating,
    RatingAction, RatingState, SegmentAction, SegmentedControl, SegmentedControlAction,
    SegmentedControlState, SegmentedField, SelectBox, SelectBoxAction, SelectBoxGroup,
    SelectBoxGroupAction, SelectBoxGroupState, SelectBoxState, TagField, TagFieldAction,
    TagFieldState, TagGroup, TagGroupAction, TagGroupState, Tags, TagsAction, TagsState,
    TextAreaState, TimeField, TimeFieldAction, TimeFieldState, View,
};

use super::state::impl_widget;
use super::{Widget, space_key};

/// ラベル付き外装 (`labelled`) の本体の子。根の最後の子が積み重ね、その先頭が本体。
fn labelled_items(view: &mut View) -> Option<&mut Vec<View>> {
    view.children
        .last_mut()?
        .children
        .first_mut()
        .map(|body| &mut body.children)
}

/// ラベル付き外装の本体の先頭の子 (タグの並び) の子。
fn labelled_first_items(view: &mut View) -> Option<&mut Vec<View>> {
    view.children
        .last_mut()?
        .children
        .first_mut()?
        .children
        .first_mut()
        .map(|first| &mut first.children)
}

/// 欄の先頭の子 (区間の並び) の子。
fn segment_items(view: &mut View) -> Option<&mut Vec<View>> {
    view.children
        .first_mut()
        .map(|segments| &mut segments.children)
}

/// 区間入力へのキー・数字。消費したら `true`。
fn segment_key(input: &Input, mut send: impl FnMut(SegmentAction)) -> bool {
    match input {
        Input::Key { key, .. } => SegmentAction::from_key(*key).is_some_and(|action| {
            send(action);
            true
        }),
        Input::Text(text) if !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit()) => {
            for byte in text.bytes() {
                send(SegmentAction::Digit(byte - b'0'));
            }
            true
        }
        _ => false,
    }
}

fn is_activation(input: &Input) -> bool {
    matches!(space_key(input), Some(Key::Enter | Key::Character(' ')))
}

impl_widget! {
    TextAreaState { interactive, hover, text_edit }
    FieldGroupState {}
    FormItemState {}
    FieldState {}
    InFieldProgressCircleState {}
}

impl Widget for CalendarState {
    impl_widget!(@ interactive);
    impl_widget!(@ ordinal);
    impl_widget!(@ item_interactive);

    fn tag_items(&self, view: &mut View, tag: &dyn Fn(Option<usize>) -> u32) {
        fn walk(state: &CalendarState, view: &mut View, tag: &dyn Fn(Option<usize>) -> u32) {
            if let Some(hit) = view.target.and_then(CalendarHit::from_tag) {
                let ordinal = match hit {
                    CalendarHit::Previous => 0,
                    CalendarHit::Next => 1,
                    CalendarHit::Day(date) => {
                        2 + state
                            .months()
                            .into_iter()
                            .flat_map(|month| {
                                (1..=month.days()).filter_map(move |day| month.date(day))
                            })
                            .position(|candidate| candidate == date)
                            .unwrap_or(0)
                    }
                };
                view.target = Some(tag(Some(ordinal)));
            }
            for child in &mut view.children {
                walk(state, child, tag);
            }
        }
        // 根の target はホストのものなので、子から付ける。
        for child in &mut view.children {
            walk(self, child, tag);
        }
    }

    fn key(&mut self, input: &Input) -> bool {
        let Some(key) = space_key(input) else {
            return false;
        };
        if !matches!(
            key,
            Key::ArrowLeft
                | Key::ArrowRight
                | Key::ArrowUp
                | Key::ArrowDown
                | Key::Home
                | Key::End
                | Key::PageUp
                | Key::PageDown
                | Key::Enter
                | Key::Character(' ')
        ) {
            return false;
        }
        let _ = Calendar.reduce(self, CalendarAction::Key(key));
        true
    }
}

macro_rules! impl_segment_field {
    ($state:ty, $reducer:ident, $action:ident, $items:ident) => {
        impl Widget for $state {
            impl_widget!(@ interactive);
            impl_widget!(@ hover);
            impl_widget!(@ ordinal);

            fn item_children<'v>(&self, view: &'v mut View) -> Option<&'v mut Vec<View>> {
                $items(view)
            }

            fn key(&mut self, input: &Input) -> bool {
                segment_key(input, |action| {
                    let _ = $reducer.reduce(self, $action::Segment(action));
                })
            }
        }
    };
}

impl_segment_field!(DateFieldState, DateField, DateFieldAction, segment_items);
impl_segment_field!(TimeFieldState, TimeField, TimeFieldAction, segment_items);

impl Widget for DatePickerState {
    impl_widget!(@ interactive);
    impl_widget!(@ hover);
    impl_widget!(@ side_press);
    impl_widget!(@ ordinal);

    fn item_children<'v>(&self, view: &'v mut View) -> Option<&'v mut Vec<View>> {
        labelled_first_items(view)
    }

    fn key(&mut self, input: &Input) -> bool {
        if matches!(
            input,
            Input::Key {
                key: Key::Escape,
                ..
            }
        ) && self.is_open()
        {
            let _ = DatePicker.reduce(self, DatePickerAction::Dismiss);
            return true;
        }
        if matches!(
            input,
            Input::Key {
                key: Key::Enter,
                ..
            }
        ) {
            let _ = DatePicker.reduce(self, DatePickerAction::ToggleOpen);
            return true;
        }
        let end = self.end().focused().is_some();
        segment_key(input, |action| {
            let action = if end {
                DatePickerAction::End(action)
            } else {
                DatePickerAction::Start(action)
            };
            let _ = DatePicker.reduce(self, action);
        })
    }
}

impl Widget for SegmentedField {
    impl_widget!(@ ordinal);
    impl_widget!(@ item_children);

    fn key(&mut self, input: &Input) -> bool {
        segment_key(input, |action| self.reduce(action))
    }
}

impl Widget for CheckboxGroupState {
    impl_widget!(@ ordinal);
    impl_widget!(@ item_interactive);

    fn item_children<'v>(&self, view: &'v mut View) -> Option<&'v mut Vec<View>> {
        labelled_items(view)
    }

    fn key(&mut self, input: &Input) -> bool {
        let Some(key) = space_key(input) else {
            return false;
        };
        let focused = self.items.iter().position(|item| item.focused);
        let len = self.items.len();
        if len == 0 {
            return false;
        }
        let action = match key {
            Key::ArrowDown | Key::ArrowRight => {
                CheckboxGroupAction::SetFocused(Some(focused.map_or(0, |i| (i + 1) % len)))
            }
            Key::ArrowUp | Key::ArrowLeft => CheckboxGroupAction::SetFocused(Some(
                focused.map_or(len - 1, |i| (i + len - 1) % len),
            )),
            Key::Home => CheckboxGroupAction::SetFocused(Some(0)),
            Key::End => CheckboxGroupAction::SetFocused(Some(len - 1)),
            Key::Enter | Key::Character(' ') => CheckboxGroupAction::Toggle(focused.unwrap_or(0)),
            _ => return false,
        };
        let _ = CheckboxGroup.reduce(self, action);
        true
    }
}

impl Widget for RadioGroupState {
    impl_widget!(@ ordinal);
    impl_widget!(@ item_interactive);

    fn item_children<'v>(&self, view: &'v mut View) -> Option<&'v mut Vec<View>> {
        labelled_items(view)
    }

    fn key(&mut self, input: &Input) -> bool {
        let Some(key) = space_key(input) else {
            return false;
        };
        if !matches!(
            key,
            Key::ArrowLeft
                | Key::ArrowRight
                | Key::ArrowUp
                | Key::ArrowDown
                | Key::Home
                | Key::End
                | Key::Character(' ')
        ) {
            return false;
        }
        let _ = RadioGroup.reduce(self, RadioGroupAction::Key(key));
        true
    }
}

impl Widget for TagGroupState {
    impl_widget!(@ ordinal);
    impl_widget!(@ item_interactive);

    fn item_children<'v>(&self, view: &'v mut View) -> Option<&'v mut Vec<View>> {
        labelled_first_items(view)
    }

    fn key(&mut self, input: &Input) -> bool {
        tags_key(input, |action| {
            let _ = TagGroup.reduce(self, TagGroupAction::Tags(action));
        })
    }
}

impl Widget for TagFieldState {
    impl_widget!(@ interactive);
    impl_widget!(@ hover);
    impl_widget!(@ text_edit);
    impl_widget!(@ ordinal);

    fn item_children<'v>(&self, view: &'v mut View) -> Option<&'v mut Vec<View>> {
        labelled_first_items(view)
    }

    fn key(&mut self, input: &Input) -> bool {
        match input {
            Input::Key {
                key: Key::ArrowDown | Key::ArrowUp | Key::Enter,
                ..
            } => {
                let Input::Key { key, .. } = input else {
                    unreachable!()
                };
                let _ = TagField.reduce(self, TagFieldAction::Key(*key));
                true
            }
            Input::Key {
                key: Key::Escape, ..
            } if self.open => {
                let _ = TagField.reduce(self, TagFieldAction::Dismiss);
                true
            }
            Input::Key {
                key: Key::Backspace,
                ..
            } if self.input.text.is_empty() && !self.tags.items.is_empty() => {
                let _ = TagField.reduce(self, TagFieldAction::DeleteBackward);
                true
            }
            _ => false,
        }
    }
}

/// Tags 系のキー。消費したら `true`。
fn tags_key(input: &Input, mut send: impl FnMut(TagsAction)) -> bool {
    let Some(key) = space_key(input) else {
        return false;
    };
    let action = match key {
        Key::ArrowRight => TagsAction::FocusNext,
        Key::ArrowLeft => TagsAction::FocusPrevious,
        Key::Home => TagsAction::SetFocused(Some(0)),
        Key::Delete | Key::Backspace => TagsAction::DeleteFocused,
        _ => return false,
    };
    send(action);
    true
}

impl Widget for RatingState {
    impl_widget!(@ interactive);
    impl_widget!(@ ordinal);
    impl_widget!(@ item_interactive);
    impl_widget!(@ item_children);

    fn key(&mut self, input: &Input) -> bool {
        let Some(key) = space_key(input) else {
            return false;
        };
        let action = match key {
            Key::ArrowRight | Key::ArrowUp => RatingAction::Increment,
            Key::ArrowLeft | Key::ArrowDown => RatingAction::Decrement,
            Key::Home => RatingAction::SetValue(0.0),
            Key::End => RatingAction::SetValue(5.0),
            Key::Character(c) if ('0'..='5').contains(&c) => {
                RatingAction::SetValue(f64::from(c as u32 - '0' as u32))
            }
            _ => return false,
        };
        let _ = Rating.reduce(self, action);
        true
    }
}

impl Widget for SegmentedControlState {
    impl_widget!(@ ordinal);
    impl_widget!(@ item_interactive);
    impl_widget!(@ item_children);

    fn key(&mut self, input: &Input) -> bool {
        let Some(key) = space_key(input) else {
            return false;
        };
        if !matches!(
            key,
            Key::ArrowLeft
                | Key::ArrowRight
                | Key::ArrowUp
                | Key::ArrowDown
                | Key::Home
                | Key::End
                | Key::Enter
                | Key::Character(' ')
        ) {
            return false;
        }
        let _ = SegmentedControl.reduce(self, SegmentedControlAction::Key(key));
        true
    }
}

impl Widget for SelectBoxState {
    impl_widget!(@ interactive);
    impl_widget!(@ activatable);
    impl_widget!(@ hover);
    impl_widget!(@ hold_active);

    fn key(&mut self, input: &Input) -> bool {
        if !is_activation(input) {
            return false;
        }
        let _ = SelectBox.reduce(self, SelectBoxAction::Activate);
        true
    }
}

impl Widget for SelectBoxGroupState {
    impl_widget!(@ ordinal);
    impl_widget!(@ item_children);

    fn key(&mut self, input: &Input) -> bool {
        let Some(key) = space_key(input) else {
            return false;
        };
        let len = self.items.len();
        if len == 0 {
            return false;
        }
        let current = self.selected().iter().next().copied().unwrap_or(0);
        let next = match key {
            Key::ArrowRight | Key::ArrowDown => (current + 1) % len,
            Key::ArrowLeft | Key::ArrowUp => (current + len - 1) % len,
            Key::Home => 0,
            Key::End => len - 1,
            _ => return false,
        };
        let _ = SelectBoxGroup.reduce(self, SelectBoxGroupAction::Clear);
        let _ = SelectBoxGroup.reduce(self, SelectBoxGroupAction::Toggle(next));
        true
    }
}

impl Widget for TagsState {
    impl_widget!(@ ordinal);
    impl_widget!(@ item_interactive);
    impl_widget!(@ item_children);

    fn key(&mut self, input: &Input) -> bool {
        tags_key(input, |action| {
            let _ = Tags.reduce(self, action);
        })
    }
}

impl Widget for InfieldButtonState {
    impl_widget!(@ interactive);
    impl_widget!(@ activatable);
    impl_widget!(@ hover);
    impl_widget!(@ hold_active);

    fn key(&mut self, input: &Input) -> bool {
        if !is_activation(input) {
            return false;
        }
        let _ = InfieldButton.reduce(self, InfieldButtonAction::Click);
        true
    }
}

impl Widget for DisclosureState {
    impl_widget!(@ activatable);

    fn key(&mut self, input: &Input) -> bool {
        if !is_activation(input) {
            return false;
        }
        let _ = Disclosure.reduce(self, DisclosureAction::Toggle);
        true
    }
}
