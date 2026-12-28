//! `ActionMenu` ウィジェット (SWC)。`ActionButton` を押すと `Menu` が開く。
//!
//! 状態は `ActionButtonState`, `PopoverState`, `MenuState` の合成で、子の Reducer は `Scope` で持ち上げる。
//! `PopoverState` は開閉と配置 (`placement`) だけを持つ。面は `Menu` 自身が描く。
//! ボタンのキー: 閉じている間、`Enter`, `Space`, `ArrowDown` は先頭、`ArrowUp` は末尾の項目へフォーカスして開く。
//! 開いている間、根の階層の `Escape` で閉じる。他のキーは `Menu` へ渡す。項目が実行されると閉じる。

use std::time::Duration;

use crate::tokens::{Scale, Theme};
use accesskit::Role;
use contixion_core::{Effect, Lens, Prism, Reducer, Scope};
use contixion_icons::IconName;
use contixion_input::Key;

use crate::view::{Measure, View};
use contixion_widgets::{
    ActionButton, ActionButtonAction, ActionButtonState, Menu, MenuAction, MenuPart, MenuSite,
    MenuState, Popover, PopoverAction, PopoverState,
};

/// 面とボタンの間隔。
const GAP: f32 = 4.0;

#[derive(Debug, Clone, PartialEq)]
pub struct ActionMenuState {
    pub button: ActionButtonState,
    pub popover: PopoverState,
    pub menu: MenuState,
}

impl Default for ActionMenuState {
    fn default() -> Self {
        let mut menu = MenuState::new();
        menu.snap_open(false);
        Self {
            button: ActionButtonState::new().with_icon(IconName::More),
            popover: PopoverState::new(),
            menu,
        }
    }
}

impl ActionMenuState {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn with_button(mut self, button: ActionButtonState) -> Self {
        self.button = button;
        self
    }

    #[must_use]
    pub fn with_popover(mut self, popover: PopoverState) -> Self {
        self.menu.snap_open(popover.open);
        self.popover = popover;
        self
    }

    #[must_use]
    pub fn with_menu(mut self, mut menu: MenuState) -> Self {
        menu.snap_open(self.popover.open);
        self.menu = menu;
        self
    }

    #[must_use]
    pub fn with_open(mut self, open: bool) -> Self {
        self.popover = self.popover.with_open(open);
        self.menu.snap_open(open);
        self
    }

    /// 面を描くべきか。退場の完了までは真。
    #[must_use]
    pub fn is_present(&self) -> bool {
        self.popover.open || self.menu.is_exiting()
    }

    /// 開閉の遷移中か。
    #[must_use]
    pub fn animating(&self) -> bool {
        self.popover.animating() || self.menu.animating()
    }

    /// 時間を進める。まだ遷移中なら真を返す。
    pub fn tick(&mut self, dt: Duration) -> bool {
        let popover = self.popover.tick(dt);
        let menu = self.menu.tick(dt);
        popover || menu
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        self.button.accesskit_role()
    }

    /// トリガーのボタン。
    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        self.button.view(theme, scale)
    }

    /// 開いている全階層の面。閉じているときは空。`anchor` はボタンの矩形 [x, y, 幅, 高さ]。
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
        if !self.is_present() {
            return Vec::new();
        }
        let site = MenuSite {
            anchor,
            placement: self.popover.placement,
            offset: GAP,
            viewport,
        };
        self.menu.levels_with_presence(
            theme,
            scale,
            measure,
            site,
            tag,
            self.menu.presence_value_for(self.popover.open),
        )
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum ActionMenuAction {
    /// `Click` は開閉を切り替える。
    Button(ActionButtonAction),
    Popover(PopoverAction),
    Menu(MenuAction),
    /// ボタンにフォーカスがあるとき、または開いている間のキー。
    Key(Key),
    /// 経過時間を進める。
    Tick(Duration),
}

type ChildScope<C> = Scope<ActionMenuState, ActionMenuAction, C>;

fn button_scope() -> ChildScope<ActionButton> {
    Scope::new(
        ActionButton,
        Lens::new(|state| &mut state.button),
        Prism::new(
            |action| match action {
                ActionMenuAction::Button(inner) => Ok(inner),
                other => Err(other),
            },
            ActionMenuAction::Button,
        ),
    )
}

fn popover_scope() -> ChildScope<Popover> {
    Scope::new(
        Popover,
        Lens::new(|state| &mut state.popover),
        Prism::new(
            |action| match action {
                ActionMenuAction::Popover(inner) => Ok(inner),
                other => Err(other),
            },
            ActionMenuAction::Popover,
        ),
    )
}

fn menu_scope() -> ChildScope<Menu> {
    Scope::new(
        Menu,
        Lens::new(|state| &mut state.menu),
        Prism::new(
            |action| match action {
                ActionMenuAction::Menu(inner) => Ok(inner),
                other => Err(other),
            },
            ActionMenuAction::Menu,
        ),
    )
}

#[derive(Debug, Default, Clone, Copy)]
pub struct ActionMenu;

impl ActionMenu {
    /// 開き、メニューを初期状態へ戻す。
    fn open(state: &mut ActionMenuState) -> Effect<ActionMenuAction> {
        let effect = popover_scope().reduce(state, ActionMenuAction::Popover(PopoverAction::Open));
        state.menu.reset();
        effect
    }

    fn key(state: &mut ActionMenuState, key: Key) -> Effect<ActionMenuAction> {
        if !state.popover.open {
            let effect = match key {
                Key::Enter | Key::Character(' ') | Key::ArrowDown => {
                    let effect = Self::open(state);
                    state.menu.focus_first();
                    effect
                }
                Key::ArrowUp => {
                    let effect = Self::open(state);
                    state.menu.focus_last();
                    effect
                }
                _ => Effect::none(),
            };
            return effect;
        }
        if key == Key::Escape && state.menu.at_root() {
            return popover_scope().reduce(state, ActionMenuAction::Popover(PopoverAction::Close));
        }
        menu_scope().reduce(state, ActionMenuAction::Menu(MenuAction::Key(key)))
    }
}

impl Reducer for ActionMenu {
    type State = ActionMenuState;
    type Action = ActionMenuAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        let effect = match action {
            ActionMenuAction::Tick(dt) => {
                state.tick(dt);
                Effect::none()
            }
            ActionMenuAction::Key(key) => Self::key(state, key),
            ActionMenuAction::Button(ActionButtonAction::Click) => {
                if state.popover.open {
                    popover_scope().reduce(state, ActionMenuAction::Popover(PopoverAction::Close))
                } else {
                    Self::open(state)
                }
            }
            action @ ActionMenuAction::Button(_) => button_scope().reduce(state, action),
            action @ ActionMenuAction::Popover(_) => popover_scope().reduce(state, action),
            action @ ActionMenuAction::Menu(_) => {
                if !state.popover.open {
                    return Effect::none();
                }
                menu_scope().reduce(state, action)
            }
        };
        if state.popover.open && state.menu.activated().is_some() {
            state.popover.set_open(false);
        }
        // 面の存在遷移を論理開閉へ同期する (`aria-expanded` は即時)。
        if state.menu.is_open() != state.popover.open {
            state.menu.set_open(state.popover.open);
        }
        effect
    }
}
