use super::*;
use crate::host::MenuLayers;
use crate::host::Ui;
use crate::widgets::{ActionGroupState, ButtonState, ScrollAxis, ScrollPart, TabsState, View};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Probe {
    A,
    B,
    C,
}

impl SlotKey for Probe {
    const ALL: &'static [Self] = &[Self::A, Self::B, Self::C];

    fn capabilities(self) -> &'static [Capability] {
        &[]
    }
}

#[test]
fn widget_id_round_trips_slot_and_item() {
    let id = WidgetId::new(Probe::B, Some(7));
    assert_eq!(id.slot::<Probe>(), Some(Probe::B));
    assert_eq!(id.item(), Some(7));
    assert_eq!(WidgetId::new(Probe::A, None).item(), None);
    assert!(WidgetId::from_tag(5).is_none());
}

#[test]
fn tabs_items_are_list_children_unless_quiet() {
    let strip = || View::column().with(View::row().with(View::boxed()).with(View::boxed()));
    let mut view = strip();
    assert_eq!(
        TabsState::new()
            .item_children(&mut view)
            .map(|items| items.len()),
        Some(2)
    );
    let quiet = TabsState {
        quiet: true,
        ..TabsState::new()
    };
    let mut view = strip();
    assert_eq!(
        quiet.item_children(&mut view).map(|items| items.len()),
        Some(1)
    );
}

struct ProbeApp {
    ui: Ui<Probe>,
    tabs: TabsState,
    button: ButtonState,
    group: ActionGroupState,
}

impl Widgets for ProbeApp {
    type Slot = Probe;

    fn ui(&self) -> &Ui<Probe> {
        &self.ui
    }

    fn ui_mut(&mut self) -> &mut Ui<Probe> {
        &mut self.ui
    }

    fn widget(&self, slot: Probe) -> Option<&dyn Widget> {
        let widget: &dyn Widget = match slot {
            Probe::A => &self.tabs,
            Probe::B => &self.button,
            Probe::C => &self.group,
        };
        Some(widget)
    }

    fn widget_mut(&mut self, slot: Probe) -> Option<&mut dyn Widget> {
        let widget: &mut dyn Widget = match slot {
            Probe::A => &mut self.tabs,
            Probe::B => &mut self.button,
            Probe::C => &mut self.group,
        };
        Some(widget)
    }
}

#[test]
fn items_follow_the_widget_not_a_declaration() {
    let mut app = ProbeApp {
        ui: Ui::new(MenuLayers::declared()),
        tabs: TabsState::new(),
        button: ButtonState::new("Button"),
        group: ActionGroupState::action_button_group(),
    };
    assert!(app.has_items(Probe::A));
    assert!(!app.has_items(Probe::B));
    assert!(app.has_items(Probe::C));
}

#[test]
fn focus_is_held_by_groups_only() {
    let app = ProbeApp {
        ui: Ui::new(MenuLayers::declared()),
        tabs: TabsState::new(),
        button: ButtonState::new("Button"),
        group: ActionGroupState::action_button_group(),
    };
    assert!(!app.holds_focus(Probe::A));
    assert!(!app.takes_focus(Probe::B));
    assert!(app.holds_focus(Probe::C));
}

#[test]
fn scroll_host_finds_part_by_item() {
    let hosts = [
        ScrollHost::page(Probe::A),
        ScrollHost::offset(Probe::B, 100),
    ];
    let part = ScrollPart::Thumb(ScrollAxis::Vertical);
    assert_eq!(
        ScrollHost::of(&hosts, Probe::B, hosts[1].item(part)),
        Some((hosts[1], part))
    );
    assert_eq!(ScrollHost::of(&hosts, Probe::A, Some(99)), None);
}
