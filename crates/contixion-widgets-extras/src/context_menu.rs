//! `ContextMenu` ウィジェット (stage `NeoUtl`)。ポインタ位置に開く `Menu`。
//!
//! ホストは `PointerButton::Secondary` の押下で `Open { at }` を送る。`at` は論理 px の画面座標。
//! 配置は `at` を左上とし、画面端では `place` が反転する。項目が実行されるか、根の階層で `Escape` を受けると閉じる。
//! 外側クリックで閉じる規則は `OverlayStack` が持つ。

use std::time::Duration;

use crate::tokens::{Scale, Theme};
use accesskit::Role;
use contixion_core::{Effect, Reducer};

use crate::view::{Measure, View};
use contixion_input::Key;
use contixion_widgets::{Menu, MenuAction, MenuPart, MenuSite, MenuState, PopoverPlacement};

#[derive(Debug, Clone, PartialEq)]
pub struct ContextMenuState {
    pub open: bool,
    pub at: [f32; 2],
    pub menu: MenuState,
}

impl Default for ContextMenuState {
    fn default() -> Self {
        let mut menu = MenuState::new();
        menu.snap_open(false);
        Self {
            open: false,
            at: [0.0, 0.0],
            menu,
        }
    }
}

impl ContextMenuState {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn with_open(mut self, open: bool) -> Self {
        self.open = open;
        self.menu.snap_open(open);
        self
    }

    /// 面を描くべきか。退場の完了までは真。
    #[must_use]
    pub fn is_present(&self) -> bool {
        self.open || self.menu.is_exiting()
    }

    /// 開閉の遷移中か。
    #[must_use]
    pub fn animating(&self) -> bool {
        self.menu.animating()
    }

    /// 時間を進める。まだ遷移中なら真を返す。
    pub fn tick(&mut self, dt: Duration) -> bool {
        self.menu.tick(dt)
    }

    fn set_open(&mut self, open: bool) {
        self.open = open;
        self.menu.set_open(open);
    }

    #[must_use]
    pub const fn with_at(mut self, at: [f32; 2]) -> Self {
        self.at = at;
        self
    }

    #[must_use]
    pub fn with_menu(mut self, mut menu: MenuState) -> Self {
        menu.snap_open(self.open);
        self.menu = menu;
        self
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::Menu
    }

    /// 開いているとき、根の階層の面。閉じているときは空。
    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        if self.is_present() {
            self.menu
                .view_with_presence(theme, scale, self.menu.presence_value_for(self.open))
        } else {
            View::empty()
        }
    }

    /// 開いている全階層の面 (`MenuState::levels`)。閉じているときは空。
    #[must_use]
    pub fn overlays(
        &self,
        theme: Theme,
        scale: Scale,
        measure: Measure<'_>,
        viewport: [f32; 2],
        tag: impl Fn(MenuPart) -> u32,
    ) -> Vec<View> {
        if !self.is_present() {
            return Vec::new();
        }
        let site = MenuSite {
            anchor: [self.at[0], self.at[1], 0.0, 0.0],
            placement: PopoverPlacement::Bottom,
            offset: 0.0,
            viewport,
        };
        self.menu.levels_with_presence(
            theme,
            scale,
            measure,
            site,
            tag,
            self.menu.presence_value_for(self.open),
        )
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum ContextMenuAction {
    Open {
        at: [f32; 2],
    },
    Close,
    Menu(MenuAction),
    /// 経過時間を進める。
    Tick(Duration),
}

#[derive(Debug, Default, Clone, Copy)]
pub struct ContextMenu;

impl Reducer for ContextMenu {
    type State = ContextMenuState;
    type Action = ContextMenuAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            ContextMenuAction::Open { at } => {
                state.menu.reset();
                state.at = at;
                state.set_open(true);
            }
            ContextMenuAction::Close => state.set_open(false),
            ContextMenuAction::Tick(dt) => {
                state.tick(dt);
            }
            ContextMenuAction::Menu(action) => {
                if !state.open {
                    return Effect::none();
                }
                if action == MenuAction::Key(Key::Escape) && state.menu.at_root() {
                    state.set_open(false);
                    return Effect::none();
                }
                let effect = Menu.reduce(&mut state.menu, action);
                if state.menu.activated().is_some() {
                    state.set_open(false);
                }
                return effect.map(ContextMenuAction::Menu);
            }
        }
        Effect::none()
    }
}
