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
    let quiet = TabsState::new().with_quiet(true);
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ScrollProbe {
    Page,
    List,
    Table,
    Tree,
    Menu,
}

impl SlotKey for ScrollProbe {
    const ALL: &'static [Self] = &[Self::Page, Self::List, Self::Table, Self::Tree, Self::Menu];

    fn capabilities(self) -> &'static [Capability] {
        &[]
    }
}

struct ScrollApp {
    ui: Ui<ScrollProbe>,
    page: crate::widgets::ScrollViewState,
    list: crate::widgets::ListViewState,
    table: crate::widgets::TableState,
    tree: crate::widgets::TreeViewState,
    menu: crate::widgets::MenuState,
}

impl Widgets for ScrollApp {
    type Slot = ScrollProbe;

    fn ui(&self) -> &Ui<ScrollProbe> {
        &self.ui
    }

    fn ui_mut(&mut self) -> &mut Ui<ScrollProbe> {
        &mut self.ui
    }

    fn widget(&self, slot: ScrollProbe) -> Option<&dyn Widget> {
        let widget: &dyn Widget = match slot {
            ScrollProbe::Page => &self.page,
            ScrollProbe::List => &self.list,
            ScrollProbe::Table => &self.table,
            ScrollProbe::Tree => &self.tree,
            ScrollProbe::Menu => &self.menu,
        };
        Some(widget)
    }

    fn widget_mut(&mut self, slot: ScrollProbe) -> Option<&mut dyn Widget> {
        let widget: &mut dyn Widget = match slot {
            ScrollProbe::Page => &mut self.page,
            ScrollProbe::List => &mut self.list,
            ScrollProbe::Table => &mut self.table,
            ScrollProbe::Tree => &mut self.tree,
            ScrollProbe::Menu => &mut self.menu,
        };
        Some(widget)
    }
}

#[test]
fn host_ticks_every_scroll_without_owner_wiring() {
    use crate::widgets::{ScrollAxes, ScrollViewAction, SelectionMode};
    use std::time::Duration;

    let mut app = ScrollApp {
        ui: Ui::new(MenuLayers::declared()),
        page: crate::widgets::ScrollViewState::new(ScrollAxes::Vertical),
        list: crate::widgets::ListViewState::new(100, SelectionMode::Single),
        table: crate::widgets::TableState::new(100),
        tree: crate::widgets::TreeViewState::new(SelectionMode::Single),
        menu: crate::widgets::MenuState::new(),
    };
    app.ui.motion = contixion_widgets_core::MotionPreference::Full;
    // 全スクロールを滑走状態にする (所有者は tick しない)。
    for slot in [
        ScrollProbe::Page,
        ScrollProbe::List,
        ScrollProbe::Table,
        ScrollProbe::Tree,
    ] {
        let scroll = app.widget_mut(slot).and_then(Widget::scrollable).unwrap();
        scroll.scroll(ScrollViewAction::Measured {
            viewport: [100.0, 100.0],
            content: [100.0, 400.0],
        });
        scroll.scroll(ScrollViewAction::Wheel {
            dx: 0.0,
            dy: -100.0,
        });
        assert!(scroll.scroll_animating());
        assert_eq!(scroll.scroll_state().offset[1], 0.0);
    }
    app.menu.scroll.viewport = [100.0, 100.0];
    app.menu.scroll.content = [100.0, 400.0];
    {
        use contixion_core::Reducer;
        let _ = crate::widgets::ScrollView.reduce(
            &mut app.menu.scroll,
            ScrollViewAction::Wheel {
                dx: 0.0,
                dy: -100.0,
            },
        );
    }
    assert!(app.scrolls_animating());
    assert!(app.surfaces_animating(), "メニュー内蔵も animating に含む");

    // ホストの一括 tick だけで全て進む。
    assert!(app.tick_surfaces(Duration::from_millis(80)));
    assert!(app.tick_scrolls(Duration::from_millis(80)));
    for offset in [
        app.page.offset[1],
        app.list.scroll.offset[1],
        app.table.scroll.offset[1],
        app.tree.scroll.offset[1],
        app.menu.scroll.offset[1],
    ] {
        assert!(offset > 50.0 && offset < 100.0, "{offset}");
    }

    // 収束後は animating が落ちる。
    assert!(!app.tick_surfaces(Duration::from_secs(2)));
    assert!(!app.tick_scrolls(Duration::from_secs(2)));
    assert!(!app.scrolls_animating());
    assert!(!app.surfaces_animating());
    assert_eq!(app.page.offset[1], 100.0);
    assert_eq!(app.menu.scroll.offset[1], 100.0);
}

#[test]
fn form_widgets_receive_items_and_keys_through_host_traits() {
    use crate::tokens::{Scale, Theme};
    use crate::widgets::{
        CalendarDate, CalendarState, CheckboxGroupState, DateFieldState, RatingState,
        TagFieldState, YearMonth,
    };
    use contixion_input::{Input, Key, Modifiers};

    let key = |key| Input::Key {
        key,
        modifiers: Modifiers::default(),
    };

    // Calendar: 入れ子の日セルへ序数 tag が付き、序数で日を選べる。
    let mut calendar = CalendarState::new()
        .with_month(YearMonth::new(2026, 12).unwrap())
        .with_date(CalendarDate::new(2026, 12, 1).unwrap());
    let mut view = calendar.view(Theme::Light, Scale::Desktop);
    calendar.tag_items(&mut view, &|item| 1000 + item.unwrap_or(0) as u32);
    fn tags(view: &View, out: &mut Vec<u32>) {
        if let Some(tag) = view.target.filter(|tag| *tag >= 1000) {
            out.push(tag);
        }
        for child in &view.children {
            tags(child, out);
        }
    }
    let mut found = Vec::new();
    tags(&view, &mut found);
    assert_eq!(found.len(), 2 + 31, "前月・次月・12月の日");
    assert!(calendar.key(&key(Key::ArrowRight)));
    assert_eq!(
        calendar.focused(),
        CalendarDate::new(2026, 12, 2),
        "矢印で焦点が進む"
    );

    // CheckboxGroup: ラベル付き外装の本体の子が項目になる。
    let mut group = CheckboxGroupState::new()
        .with_label("Notifications")
        .with_item("Email")
        .with_item("Push");
    let mut view = group.view(Theme::Light, Scale::Desktop);
    assert_eq!(
        group.item_children(&mut view).map(|items| items.len()),
        Some(2)
    );
    assert!(group.key(&key(Key::ArrowDown)));
    assert!(group.key(&Input::Text(" ".into())));
    assert_eq!(group.selected(), vec![0]);

    // DateField: 数字入力が区間へ入る。
    let mut date = DateFieldState::new();
    assert!(date.key(&key(Key::ArrowRight)));
    assert_eq!(date.segments().focused(), Some(0));
    assert!(date.key(&Input::Text("12".into())));
    assert_eq!(date.segments().focused(), Some(1));
    assert!(date.key(&Input::Text("28".into())));
    assert_eq!(date.segments().focused(), Some(2));

    // Rating: 矢印で増減する。
    let mut rating = RatingState::new(3.0);
    assert!(rating.key(&key(Key::ArrowRight)));
    assert_eq!(rating.stars(), 4);

    // TagField: Enter で入力がタグになり、空入力の Backspace で末尾が消える。
    let mut tag_field = TagFieldState::new().with_tag("Rust");
    tag_field.input.text = "Design".into();
    assert!(tag_field.key(&key(Key::Enter)));
    assert_eq!(tag_field.tags.items.len(), 2);
    assert!(tag_field.key(&key(Key::Backspace)));
    assert_eq!(tag_field.tags.items.len(), 1);
}
