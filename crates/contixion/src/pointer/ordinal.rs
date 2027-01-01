use contixion_core::Reducer;

use crate::num::{f32_usize, usize_f32};
use crate::widgets::{
    Accordion, AccordionAction, AccordionState, ActionBar, ActionBarAction, ActionBarState,
    Breadcrumbs, BreadcrumbsAction, BreadcrumbsState, ButtonGroupState, Calendar, CalendarAction,
    CalendarHit, CalendarState, CheckboxGroup, CheckboxGroupAction, CheckboxGroupState,
    CloseButtonAction, DateField, DateFieldAction, DateFieldState, DatePicker, DatePickerAction,
    DatePickerState, Menu, MenuAction, MenuState, RadioGroup, RadioGroupAction, RadioGroupState,
    Rating, RatingAction, RatingState, SegmentAction, SegmentedControl, SegmentedControlAction,
    SegmentedControlState, SegmentedField, SelectBoxGroup, SelectBoxGroupAction,
    SelectBoxGroupState, Sidenav, SidenavAction, SidenavState, SwatchGroup, SwatchGroupAction,
    SwatchGroupState, Table, TableAction, TableState, Tabs, TabsAction, TabsState, TagField,
    TagFieldAction, TagFieldState, TagGroup, TagGroupAction, TagGroupState, Tags, TagsAction,
    TagsState, TimeField, TimeFieldAction, TimeFieldState, TopNav, TopNavAction, TopNavState,
};
use contixion_layout::LayoutRect;
use std::f32::consts::TAU;

#[must_use]
pub fn equal_cell(position: f32, origin: f32, extent: f32, count: usize) -> Option<usize> {
    let offset = position - origin;
    if count == 0 || !(0.0..extent).contains(&offset) {
        return None;
    }
    Some(f32_usize(offset / extent * usize_f32(count)).min(count - 1))
}

#[must_use]
pub const fn fraction(value: f32, start: f32, extent: f32) -> f32 {
    if extent > 0.0 {
        ((value - start) / extent).clamp(0.0, 1.0)
    } else {
        0.0
    }
}

#[must_use]
pub fn turn_at(r: &LayoutRect, x: f32, y: f32) -> f32 {
    let (cx, cy) = (r.x + r.width / 2.0, r.y + r.height / 2.0);
    ((x - cx).atan2(cy - y) / TAU).rem_euclid(1.0)
}

#[must_use]
pub const fn crumb_index(ordinal: usize) -> Option<usize> {
    let item = ordinal / 2;
    if ordinal == item * 2 {
        Some(item)
    } else {
        None
    }
}

#[must_use]
pub fn accordion_item(state: &AccordionState, ordinal: usize) -> Option<usize> {
    let mut at = 0;
    for item in 0..state.items.len() {
        if at == ordinal {
            return Some(item);
        }
        at += if state.open_indexes.contains(&item) {
            3
        } else {
            2
        };
    }
    None
}

pub trait Ordinal {
    fn select_ordinal(&mut self, ordinal: usize);
}

impl Ordinal for MenuState {
    fn select_ordinal(&mut self, ordinal: usize) {
        let _ = Menu.reduce(self, MenuAction::Select(ordinal));
    }
}

impl Ordinal for ButtonGroupState {
    fn select_ordinal(&mut self, ordinal: usize) {
        if ordinal < self.items.len() {
            self.clicked = Some(ordinal);
        }
    }
}

impl Ordinal for SwatchGroupState {
    fn select_ordinal(&mut self, ordinal: usize) {
        let action = match self.items.get(ordinal).map(|item| item.value.clone()) {
            Some(value) if self.selected.as_ref() == Some(&value) => {
                SwatchGroupAction::ClearSelection
            }
            Some(value) => SwatchGroupAction::Select(value),
            None => return,
        };
        let _ = SwatchGroup.reduce(self, action);
    }
}

impl Ordinal for ActionBarState {
    fn select_ordinal(&mut self, ordinal: usize) {
        if ordinal == 0 {
            let action = ActionBarAction::CloseButton(CloseButtonAction::Click);
            let _ = ActionBar.reduce(self, action);
        }
    }
}

impl Ordinal for SidenavState {
    fn select_ordinal(&mut self, ordinal: usize) {
        let _ = Sidenav.reduce(self, SidenavAction::Select(ordinal));
    }
}

impl Ordinal for TopNavState {
    fn select_ordinal(&mut self, ordinal: usize) {
        let _ = TopNav.reduce(self, TopNavAction::Select(ordinal));
    }
}

impl Ordinal for AccordionState {
    fn select_ordinal(&mut self, ordinal: usize) {
        if let Some(item) = accordion_item(self, ordinal) {
            let _ = Accordion.reduce(self, AccordionAction::Toggle(item));
        }
    }
}

impl Ordinal for BreadcrumbsState {
    fn select_ordinal(&mut self, ordinal: usize) {
        if let Some(item) = crumb_index(ordinal) {
            let _ = Breadcrumbs.reduce(self, BreadcrumbsAction::Select(item));
        }
    }
}

impl Ordinal for TableState {
    fn select_ordinal(&mut self, ordinal: usize) {
        if ordinal < self.row_count {
            let action = if self.selection.contains(&ordinal) {
                TableAction::DeselectRow(ordinal)
            } else {
                TableAction::SelectRow(ordinal)
            };
            let _ = Table.reduce(self, action);
        }
    }
}

impl Ordinal for TabsState {
    fn select_ordinal(&mut self, ordinal: usize) {
        if self.items.get(ordinal).is_some_and(|tab| !tab.disabled) {
            let _ = Tabs.reduce(self, TabsAction::SelectTab(ordinal));
        }
    }
}

macro_rules! impl_ordinal {
    ($($state:ty, $reducer:ident, $action:expr);+ $(;)?) => {$(
        impl Ordinal for $state {
            fn select_ordinal(&mut self, ordinal: usize) {
                let _ = $reducer.reduce(self, $action(ordinal));
            }
        }
    )+};
}

impl_ordinal! {
    RatingState, Rating, RatingAction::Select;
    SelectBoxGroupState, SelectBoxGroup, SelectBoxGroupAction::Toggle;
    TagsState, Tags, TagsAction::Remove;
}

impl Ordinal for CheckboxGroupState {
    fn select_ordinal(&mut self, ordinal: usize) {
        let _ = CheckboxGroup.reduce(self, CheckboxGroupAction::SetFocused(Some(ordinal)));
        let _ = CheckboxGroup.reduce(self, CheckboxGroupAction::Toggle(ordinal));
    }
}

impl Ordinal for RadioGroupState {
    fn select_ordinal(&mut self, ordinal: usize) {
        let _ = RadioGroup.reduce(self, RadioGroupAction::SetFocused(Some(ordinal)));
        let _ = RadioGroup.reduce(self, RadioGroupAction::Select(ordinal));
    }
}

impl Ordinal for SegmentedControlState {
    fn select_ordinal(&mut self, ordinal: usize) {
        let _ = SegmentedControl.reduce(self, SegmentedControlAction::SetFocused(Some(ordinal)));
        let _ = SegmentedControl.reduce(self, SegmentedControlAction::Select(ordinal));
    }
}

/// Segments and separators alternate, so only even ordinals are segments.
const fn segment_index(ordinal: usize) -> Option<usize> {
    if ordinal.is_multiple_of(2) {
        Some(ordinal / 2)
    } else {
        None
    }
}

impl Ordinal for SegmentedField {
    fn select_ordinal(&mut self, ordinal: usize) {
        if let Some(index) = segment_index(ordinal) {
            self.reduce(SegmentAction::SetFocused(Some(index)));
        }
    }
}

impl Ordinal for DateFieldState {
    fn select_ordinal(&mut self, ordinal: usize) {
        if let Some(index) = segment_index(ordinal) {
            let action = DateFieldAction::Segment(SegmentAction::SetFocused(Some(index)));
            let _ = DateField.reduce(self, action);
        }
    }
}

impl Ordinal for TimeFieldState {
    fn select_ordinal(&mut self, ordinal: usize) {
        if let Some(index) = segment_index(ordinal) {
            let action = TimeFieldAction::Segment(SegmentAction::SetFocused(Some(index)));
            let _ = TimeField.reduce(self, action);
        }
    }
}

impl Ordinal for DatePickerState {
    fn select_ordinal(&mut self, ordinal: usize) {
        if let Some(index) = segment_index(ordinal) {
            let action = DatePickerAction::Start(SegmentAction::SetFocused(Some(index)));
            let _ = DatePicker.reduce(self, action);
        }
    }
}

impl Ordinal for TagFieldState {
    fn select_ordinal(&mut self, ordinal: usize) {
        let action = TagFieldAction::Tags(TagsAction::Remove(ordinal));
        let _ = TagField.reduce(self, action);
    }
}

impl Ordinal for TagGroupState {
    fn select_ordinal(&mut self, ordinal: usize) {
        let action = TagGroupAction::Tags(TagsAction::Remove(ordinal));
        let _ = TagGroup.reduce(self, action);
    }
}

/// Calendar ordinals: 0 previous, 1 next, 2+ the shown days in month order.
#[must_use]
pub fn calendar_hit(state: &CalendarState, ordinal: usize) -> Option<CalendarHit> {
    match ordinal {
        0 => Some(CalendarHit::Previous),
        1 => Some(CalendarHit::Next),
        _ => state
            .months()
            .into_iter()
            .flat_map(|month| (1..=month.days()).filter_map(move |day| month.date(day)))
            .nth(ordinal - 2)
            .map(CalendarHit::Day),
    }
}

impl Ordinal for CalendarState {
    fn select_ordinal(&mut self, ordinal: usize) {
        if let Some(hit) = calendar_hit(self, ordinal) {
            let _ = Calendar.reduce(self, CalendarAction::Activate(hit));
        }
    }
}

pub trait ItemInteractive {
    fn set_item_hovered(&mut self, ordinal: Option<usize>);
    fn set_item_active(&mut self, ordinal: Option<usize>);
}

impl ItemInteractive for AccordionState {
    fn set_item_hovered(&mut self, ordinal: Option<usize>) {
        let item = ordinal.and_then(|ordinal| accordion_item(self, ordinal));
        let _ = Accordion.reduce(self, AccordionAction::SetHovered(item));
    }

    fn set_item_active(&mut self, ordinal: Option<usize>) {
        let item = ordinal.and_then(|ordinal| accordion_item(self, ordinal));
        let _ = Accordion.reduce(self, AccordionAction::SetActive(item));
    }
}

impl ItemInteractive for BreadcrumbsState {
    fn set_item_hovered(&mut self, ordinal: Option<usize>) {
        let item = ordinal.and_then(crumb_index);
        let _ = Breadcrumbs.reduce(self, BreadcrumbsAction::SetHovered(item));
    }

    fn set_item_active(&mut self, ordinal: Option<usize>) {
        let item = ordinal.and_then(crumb_index);
        let _ = Breadcrumbs.reduce(self, BreadcrumbsAction::SetActive(item));
    }
}

impl ItemInteractive for SidenavState {
    fn set_item_hovered(&mut self, ordinal: Option<usize>) {
        let _ = Sidenav.reduce(self, SidenavAction::SetHovered(ordinal));
    }

    fn set_item_active(&mut self, ordinal: Option<usize>) {
        let _ = Sidenav.reduce(self, SidenavAction::SetActive(ordinal));
    }
}

macro_rules! impl_item_interactive {
    ($($state:ty, $reducer:ident, $action:ident);+ $(;)?) => {$(
        impl ItemInteractive for $state {
            fn set_item_hovered(&mut self, ordinal: Option<usize>) {
                let _ = $reducer.reduce(self, $action::SetHovered(ordinal));
            }

            fn set_item_active(&mut self, ordinal: Option<usize>) {
                let _ = $reducer.reduce(self, $action::SetActive(ordinal));
            }
        }
    )+};
}

impl_item_interactive! {
    CheckboxGroupState, CheckboxGroup, CheckboxGroupAction;
    RadioGroupState, RadioGroup, RadioGroupAction;
    SegmentedControlState, SegmentedControl, SegmentedControlAction;
    TagsState, Tags, TagsAction;
}

impl ItemInteractive for RatingState {
    fn set_item_hovered(&mut self, ordinal: Option<usize>) {
        let _ = Rating.reduce(self, RatingAction::Preview(ordinal));
    }

    fn set_item_active(&mut self, ordinal: Option<usize>) {
        let _ = Rating.reduce(self, RatingAction::SetActive(ordinal.is_some()));
    }
}

impl ItemInteractive for TagGroupState {
    fn set_item_hovered(&mut self, ordinal: Option<usize>) {
        let action = TagGroupAction::Tags(TagsAction::SetHovered(ordinal));
        let _ = TagGroup.reduce(self, action);
    }

    fn set_item_active(&mut self, ordinal: Option<usize>) {
        let action = TagGroupAction::Tags(TagsAction::SetActive(ordinal));
        let _ = TagGroup.reduce(self, action);
    }
}

impl ItemInteractive for CalendarState {
    fn set_item_hovered(&mut self, ordinal: Option<usize>) {
        let date = ordinal.and_then(|ordinal| match calendar_hit(self, ordinal) {
            Some(CalendarHit::Day(date)) => Some(date),
            _ => None,
        });
        let _ = Calendar.reduce(self, CalendarAction::SetHovered(date));
    }

    fn set_item_active(&mut self, _ordinal: Option<usize>) {}
}
