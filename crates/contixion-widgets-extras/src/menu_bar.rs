//! `MenuBar` (stage `NeoUtl`).
//!
//! Closed: Left/Right (wrapping), Home, End move focus; Enter, Space, Down open on the first item,
//! Up on the last. Open: Left/Right switch menus unless navigating submenus; Escape backs out.
//! Mnemonics are unsupported.

use std::time::Duration;

use crate::tokens::{Scale, Theme};
use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_input::Key;

use crate::common::Size;
use crate::view::{self, Measure, View};
use contixion_widgets::{Menu, MenuAction, MenuPart, MenuSite, MenuState, PopoverPlacement};

#[derive(Debug, Clone, PartialEq, Default)]
pub struct MenuBarState {
    pub menus: Vec<(String, MenuState)>,
    pub open: Option<usize>,
    closing: Option<usize>,
    pub focused: Option<usize>,
}

impl MenuBarState {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn with_menu(mut self, label: impl Into<String>, mut menu: MenuState) -> Self {
        menu.snap_open(false);
        self.menus.push((label.into(), menu));
        self
    }

    #[must_use]
    pub fn overlay_index(&self) -> Option<usize> {
        self.open.or_else(|| {
            self.closing.filter(|&index| {
                self.menus
                    .get(index)
                    .is_some_and(|(_, menu)| menu.is_exiting())
            })
        })
    }

    #[must_use]
    pub fn is_present(&self) -> bool {
        self.overlay_index().is_some()
    }

    #[must_use]
    pub fn animating(&self) -> bool {
        self.menus.iter().any(|(_, menu)| menu.animating())
    }

    pub fn tick(&mut self, dt: Duration) -> bool {
        let mut running = false;
        for (_, menu) in &mut self.menus {
            running |= menu.tick(dt);
        }
        if self.closing.is_some_and(|index| {
            !self
                .menus
                .get(index)
                .is_some_and(|(_, menu)| menu.is_exiting())
        }) {
            self.closing = None;
        }
        running
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::MenuBar
    }

    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale, tag: impl Fn(usize) -> u32) -> View {
        let font = view::font(Size::M, scale);
        let height = MenuState::new().item_height(scale);
        let color = view::content_color(theme, scale, false);
        let hover = view::token_color("menu-item-background-color-hover", theme, scale);
        let items = self.menus.iter().enumerate().map(|(index, (label, _))| {
            let item = View::row()
                .min_height(height)
                .pad_x(12.0)
                .align_center()
                .target(tag(index))
                .with(View::text(label.clone(), font, 400.0, color));
            if self.open == Some(index) || self.focused == Some(index) {
                item.fill(hover).radius(4.0)
            } else {
                item
            }
        });
        View::row().gap(4.0).align_center().with_all(items)
    }

    #[must_use]
    pub fn overlays(
        &self,
        theme: Theme,
        scale: Scale,
        measure: Measure<'_>,
        anchor: [f32; 4],
        viewport: [f32; 2],
        tag: impl Fn(MenuPart) -> u32,
    ) -> Vec<View> {
        let Some(index) = self.overlay_index() else {
            return Vec::new();
        };
        let Some((_, menu)) = self.menus.get(index) else {
            return Vec::new();
        };
        let site = MenuSite {
            anchor,
            placement: PopoverPlacement::Bottom,
            offset: 0.0,
            viewport,
        };
        menu.levels_with_presence(
            theme,
            scale,
            measure,
            site,
            tag,
            menu.presence_value_for(self.open == Some(index)),
        )
    }

    fn open_menu(&mut self, index: usize, last: bool) {
        if self.menus.get(index).is_none() {
            return;
        }
        if let Some(previous) = self.open.filter(|&previous| previous != index) {
            if let Some((_, menu)) = self.menus.get_mut(previous) {
                menu.set_open(false);
            }
            self.closing = Some(previous);
        }
        let Some((_, menu)) = self.menus.get_mut(index) else {
            return;
        };
        menu.reset();
        menu.set_open(true);
        if last {
            menu.focus_last();
        } else {
            menu.focus_first();
        }
        self.open = Some(index);
        if self.closing == Some(index) {
            self.closing = None;
        }
        self.focused = Some(index);
    }

    fn close_menu(&mut self) {
        if let Some(index) = self.open.take() {
            if let Some((_, menu)) = self.menus.get_mut(index) {
                menu.set_open(false);
            }
            self.closing = Some(index);
        }
    }

    fn neighbor(&self, index: usize, forward: bool) -> usize {
        let count = self.menus.len().max(1);
        if forward {
            (index + 1) % count
        } else {
            (index + count - 1) % count
        }
    }

    fn forward(&mut self, action: MenuAction) -> Effect<MenuBarAction> {
        let Some((_, menu)) = self.open.and_then(|index| self.menus.get_mut(index)) else {
            return Effect::none();
        };
        let effect = Menu.reduce(menu, action);
        if self
            .open
            .and_then(|index| self.menus.get(index))
            .is_some_and(|(_, menu)| menu.activated().is_some())
        {
            self.close_menu();
        }
        effect.map(MenuBarAction::Menu)
    }

    fn key(&mut self, key: Key) -> Effect<MenuBarAction> {
        let Some(open) = self.open else {
            self.key_closed(key);
            return Effect::none();
        };
        let at_root = self.menus.get(open).is_some_and(|(_, menu)| menu.at_root());
        let opens_submenu = self
            .menus
            .get(open)
            .is_some_and(|(_, menu)| menu.focused_opens_submenu());
        match key {
            Key::Escape if at_root => {
                self.close_menu();
                Effect::none()
            }
            Key::ArrowLeft if at_root => {
                self.open_menu(self.neighbor(open, false), false);
                Effect::none()
            }
            Key::ArrowRight if !opens_submenu => {
                self.open_menu(self.neighbor(open, true), false);
                Effect::none()
            }
            key => self.forward(MenuAction::Key(key)),
        }
    }

    fn key_closed(&mut self, key: Key) {
        let count = self.menus.len();
        let current = self.focused.unwrap_or(0);
        match key {
            Key::ArrowRight => self.focused = Some(self.neighbor(current, true)),
            Key::ArrowLeft => self.focused = Some(self.neighbor(current, false)),
            Key::Home => self.focused = Some(0),
            Key::End => self.focused = count.checked_sub(1),
            Key::Enter | Key::Character(' ') | Key::ArrowDown => {
                self.open_menu(current, false);
            }
            Key::ArrowUp => self.open_menu(current, true),
            _ => {}
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum MenuBarAction {
    Open(usize),
    Hover(usize),
    Close,
    Key(Key),
    Menu(MenuAction),
    Tick(Duration),
}

#[derive(Debug, Default, Clone, Copy)]
pub struct MenuBar;

impl Reducer for MenuBar {
    type State = MenuBarState;
    type Action = MenuBarAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            MenuBarAction::Open(index) => {
                if state.open == Some(index) {
                    state.close_menu();
                } else {
                    state.open_menu(index, false);
                    if let Some((_, menu)) = state.menus.get_mut(index) {
                        menu.focused = None;
                    }
                }
            }
            MenuBarAction::Hover(index) => {
                if state.open.is_some_and(|open| open != index) {
                    state.open_menu(index, false);
                    if let Some((_, menu)) = state.menus.get_mut(index) {
                        menu.focused = None;
                    }
                }
            }
            MenuBarAction::Close => state.close_menu(),
            MenuBarAction::Tick(dt) => {
                state.tick(dt);
            }
            MenuBarAction::Key(key) => return state.key(key),
            MenuBarAction::Menu(action) => return state.forward(action),
        }
        Effect::none()
    }
}
