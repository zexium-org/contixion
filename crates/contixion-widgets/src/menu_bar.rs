//! `MenuBar` ウィジェット (stage `NeoUtl`)。横に並ぶ見出しと、それぞれの `Menu`。
//!
//! `open` が `Some` の間、見出しへのポインタ移動 (`Hover`) で開くメニューを切り替える。
//! 閉じている間のキー: `ArrowLeft`, `ArrowRight` (端で回る), `Home`, `End` で `focused` を移し、
//! `Enter`, `Space`, `ArrowDown` は先頭、`ArrowUp` は末尾の項目へフォーカスして開く。
//! 開いている間のキー: `Escape` は根の階層なら閉じ、サブメニュー内なら 1 階層戻る。
//! `ArrowLeft` は、サブメニュー内なら 1 階層戻り、根の階層なら左隣のメニューへ移る。
//! `ArrowRight` は、`Submenu` の項目なら開き、そうでなければ右隣のメニューへ移る。
//! 他のキーは開いている `Menu` へ渡す。項目が実行されると閉じる。ニーモニックは対象外。

use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_input::Key;
use contixion_tokens::{Scale, Theme};

use crate::common::Size;
use crate::menu::{Menu, MenuAction, MenuPart, MenuSite, MenuState};
use crate::popover::PopoverPlacement;
use crate::view::{self, Measure, View};

#[derive(Debug, Clone, PartialEq, Default)]
pub struct MenuBarState {
    pub menus: Vec<(String, MenuState)>,
    pub open: Option<usize>,
    /// 閉じている間にキーで選んでいる見出し。
    pub focused: Option<usize>,
}

impl MenuBarState {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn with_menu(mut self, label: impl Into<String>, menu: MenuState) -> Self {
        self.menus.push((label.into(), menu));
        self
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::MenuBar
    }

    /// 見出しの並び。`tag` は見出しの添字を `View::target` の `tag` へ変換する。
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

    /// 開いているメニューの全階層の面。閉じているときは空。`anchor` は開いている見出しの矩形。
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
        let Some((_, menu)) = self.open.and_then(|index| self.menus.get(index)) else {
            return Vec::new();
        };
        let site = MenuSite {
            anchor,
            placement: PopoverPlacement::Bottom,
            offset: 0.0,
            viewport,
        };
        menu.levels(theme, scale, measure, site, tag)
    }

    fn open_menu(&mut self, index: usize, last: bool) {
        let Some((_, menu)) = self.menus.get_mut(index) else {
            return;
        };
        menu.reset();
        if last {
            menu.focus_last();
        } else {
            menu.focus_first();
        }
        self.open = Some(index);
        self.focused = Some(index);
    }

    /// `index` から `forward` 方向へ隣の見出し。端で回る。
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
        if menu.activated().is_some() {
            self.open = None;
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
                self.open = None;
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
    /// 見出しの押下。開いている見出しなら閉じる。
    Open(usize),
    /// 見出しへのポインタ移動。メニューが開いている間だけ、開くメニューを切り替える。
    Hover(usize),
    Close,
    Key(Key),
    /// 開いているメニューへ渡す。
    Menu(MenuAction),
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
                    state.open = None;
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
            MenuBarAction::Close => state.open = None,
            MenuBarAction::Key(key) => return state.key(key),
            MenuBarAction::Menu(action) => return state.forward(action),
        }
        Effect::none()
    }
}
