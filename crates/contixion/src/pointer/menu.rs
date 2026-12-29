use std::time::Duration;

use contixion_core::Reducer;

use crate::popup::Popup;
use crate::widgets::{
    ActionButtonAction, ActionMenu, ActionMenuAction, ActionMenuState, ContextMenu,
    ContextMenuAction, ContextMenuState, Menu, MenuAction, MenuBar, MenuBarAction, MenuBarState,
    MenuState, PopoverAction,
};
use contixion_input::Key;

/// 実行された項目。`path` は外側の階層からの添字の列で、`MenuBar` では先頭が見出しの添字。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuPick {
    pub path: Vec<usize>,
    pub label: String,
}

/// 階層メニューを持つ面。`level` は階層、`index` はその階層の項目。
pub trait MenuSurface {
    fn hover(&mut self, level: usize, index: usize);
    fn activate(&mut self, level: usize, index: usize);
    fn key(&mut self, key: Key);
    /// 面を閉じる。閉じる概念を持たない面では何もしない。
    fn close(&mut self);
    /// 面が開いているか。開く概念を持たない面は `false`。
    fn is_open(&self) -> bool {
        false
    }
    /// 面を描くべきか。退場の完了までは真。既定は `is_open`。
    fn is_present(&self) -> bool {
        self.is_open()
    }
    /// 開閉の遷移中か。
    fn animating(&self) -> bool {
        false
    }
    /// 経過時間を進める。まだ遷移中なら真を返す。
    fn tick(&mut self, _dt: Duration) -> bool {
        false
    }
    /// 論理開閉を面の存在遷移へ伝える。開閉を外側が持つ面で使う。
    fn set_open(&mut self, _open: bool) {}
    /// 押下が面の一部として扱われる `item` か。外側の押下で閉じる判定に使う。
    fn owns(&self, _item: Option<usize>) -> bool {
        true
    }
    /// 面の外にある引き金の項目 `item` へのホバー。
    fn hover_trigger(&mut self, _item: usize) {}
    /// 面の外にある引き金の押下。`item` は押した項目。
    fn press_trigger(&mut self, _item: Option<usize>) {}
    /// 論理 px の位置 `at` で開く。位置で開く概念を持たない面では何もしない。
    fn open_at(&mut self, _at: [f32; 2]) {}
    /// 実行された項目を取り出す。
    fn take_pick(&mut self) -> Option<MenuPick> {
        None
    }
    /// キー操作を受ける先頭の項目へフォーカスを置く。
    fn focus_first(&mut self) {}
    /// キー操作のフォーカスを外す。
    fn release_key(&mut self) {}
    /// 面の基準にする引き金の項目。`None` は引き金の全体。
    fn anchor_item(&self) -> Option<usize> {
        None
    }
    /// 開いている面の複製。描画を持たない面は `None`。
    fn popup(&self) -> Option<Popup> {
        None
    }
}

fn pick_of(menu: &mut MenuState) -> Option<MenuPick> {
    let path = menu.take_activated()?;
    let label = menu
        .item(&path)
        .map_or_else(String::new, |item| item.label.clone());
    Some(MenuPick { path, label })
}

impl MenuSurface for MenuState {
    fn popup(&self) -> Option<Popup> {
        Some(Popup::Options(self.clone()))
    }

    /// 論理開閉は欄 (ドロップダウン) が持つため、退場中だけを存在として返す。
    fn is_present(&self) -> bool {
        self.is_exiting()
    }

    fn animating(&self) -> bool {
        MenuState::animating(self)
    }

    fn tick(&mut self, dt: Duration) -> bool {
        MenuState::tick(self, dt)
    }

    fn set_open(&mut self, open: bool) {
        MenuState::set_open(self, open);
    }

    fn hover(&mut self, level: usize, index: usize) {
        let _ = Menu.reduce(self, MenuAction::Hover { level, index });
    }

    fn activate(&mut self, level: usize, index: usize) {
        let _ = Menu.reduce(self, MenuAction::Activate { level, index });
    }

    fn key(&mut self, key: Key) {
        let _ = Menu.reduce(self, MenuAction::Key(key));
    }

    fn close(&mut self) {}

    fn take_pick(&mut self) -> Option<MenuPick> {
        pick_of(self)
    }
}

impl MenuSurface for ContextMenuState {
    fn popup(&self) -> Option<Popup> {
        Some(Popup::Context(self.clone()))
    }

    fn hover(&mut self, level: usize, index: usize) {
        let action = ContextMenuAction::Menu(MenuAction::Hover { level, index });
        let _ = ContextMenu.reduce(self, action);
    }

    fn activate(&mut self, level: usize, index: usize) {
        let action = ContextMenuAction::Menu(MenuAction::Activate { level, index });
        let _ = ContextMenu.reduce(self, action);
    }

    fn key(&mut self, key: Key) {
        let _ = ContextMenu.reduce(self, ContextMenuAction::Menu(MenuAction::Key(key)));
    }

    fn close(&mut self) {
        let _ = ContextMenu.reduce(self, ContextMenuAction::Close);
    }

    fn is_open(&self) -> bool {
        self.open
    }

    fn is_present(&self) -> bool {
        ContextMenuState::is_present(self)
    }

    fn animating(&self) -> bool {
        ContextMenuState::animating(self)
    }

    fn tick(&mut self, dt: Duration) -> bool {
        ContextMenuState::tick(self, dt)
    }

    fn owns(&self, item: Option<usize>) -> bool {
        item.is_some()
    }

    fn open_at(&mut self, at: [f32; 2]) {
        let _ = ContextMenu.reduce(self, ContextMenuAction::Open { at });
    }

    fn take_pick(&mut self) -> Option<MenuPick> {
        pick_of(&mut self.menu)
    }
}

impl MenuSurface for ActionMenuState {
    fn popup(&self) -> Option<Popup> {
        Some(Popup::Action(Box::new(self.clone())))
    }

    fn hover(&mut self, level: usize, index: usize) {
        let action = ActionMenuAction::Menu(MenuAction::Hover { level, index });
        let _ = ActionMenu.reduce(self, action);
    }

    fn activate(&mut self, level: usize, index: usize) {
        let action = ActionMenuAction::Menu(MenuAction::Activate { level, index });
        let _ = ActionMenu.reduce(self, action);
    }

    fn key(&mut self, key: Key) {
        let _ = ActionMenu.reduce(self, ActionMenuAction::Key(key));
    }

    fn close(&mut self) {
        let _ = ActionMenu.reduce(self, ActionMenuAction::Popover(PopoverAction::Close));
    }

    fn is_open(&self) -> bool {
        self.popover.open
    }

    fn is_present(&self) -> bool {
        ActionMenuState::is_present(self)
    }

    fn animating(&self) -> bool {
        ActionMenuState::animating(self)
    }

    fn tick(&mut self, dt: Duration) -> bool {
        ActionMenuState::tick(self, dt)
    }

    fn press_trigger(&mut self, _item: Option<usize>) {
        let action = ActionMenuAction::Button(ActionButtonAction::Click);
        let _ = ActionMenu.reduce(self, action);
    }

    fn take_pick(&mut self) -> Option<MenuPick> {
        pick_of(&mut self.menu)
    }
}

impl MenuSurface for MenuBarState {
    fn anchor_item(&self) -> Option<usize> {
        self.overlay_index()
    }

    fn popup(&self) -> Option<Popup> {
        Some(Popup::Bar(self.clone()))
    }

    fn hover(&mut self, level: usize, index: usize) {
        let action = MenuBarAction::Menu(MenuAction::Hover { level, index });
        let _ = MenuBar.reduce(self, action);
    }

    fn activate(&mut self, level: usize, index: usize) {
        let action = MenuBarAction::Menu(MenuAction::Activate { level, index });
        let _ = MenuBar.reduce(self, action);
    }

    fn key(&mut self, key: Key) {
        let _ = MenuBar.reduce(self, MenuBarAction::Key(key));
    }

    fn close(&mut self) {
        let _ = MenuBar.reduce(self, MenuBarAction::Close);
    }

    fn is_open(&self) -> bool {
        self.open.is_some()
    }

    fn is_present(&self) -> bool {
        MenuBarState::is_present(self)
    }

    fn animating(&self) -> bool {
        MenuBarState::animating(self)
    }

    fn tick(&mut self, dt: Duration) -> bool {
        MenuBarState::tick(self, dt)
    }

    fn hover_trigger(&mut self, item: usize) {
        let _ = MenuBar.reduce(self, MenuBarAction::Hover(item));
    }

    fn press_trigger(&mut self, item: Option<usize>) {
        if let Some(index) = item {
            let _ = MenuBar.reduce(self, MenuBarAction::Open(index));
        }
    }

    fn take_pick(&mut self) -> Option<MenuPick> {
        self.menus
            .iter_mut()
            .enumerate()
            .find_map(|(index, (_, menu))| {
                let mut pick = pick_of(menu)?;
                pick.path.insert(0, index);
                Some(pick)
            })
    }

    fn focus_first(&mut self) {
        self.focused = Some(0);
    }

    fn release_key(&mut self) {
        self.focused = None;
    }
}
