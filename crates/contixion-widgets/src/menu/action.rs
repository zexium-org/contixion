use super::*;

#[derive(Debug, Clone, PartialEq)]
pub enum MenuAction {
    Select(usize),
    AddItem(String),
    Key(Key),
    /// `level` 階層の `index` 番目へポインタが入った。より外側の階層の別の項目なら、内側の階層を閉じる。
    Hover {
        level: usize,
        index: usize,
    },
    /// `level` 階層の `index` 番目を押した。内側の階層を閉じてから実行する。
    Activate {
        level: usize,
        index: usize,
    },
    ClearTypeahead,
    /// 閉じる要求 (SDD `dismiss`)。サブメニューが開いていれば最も内側を閉じ、根では `dismissed` を立てる。
    Dismiss,
    SetActive(Option<usize>),
    ClearHover,
    SetDisabled(bool),
    /// 根の階層のスクロール。
    Scroll(ScrollViewAction),
    /// 根の面を開く (入場遷移の開始)。開閉の概念はホストが持つ。
    Open,
    /// 根の面を閉じる (退場遷移の開始)。完了まで面は残る。
    Close,
    /// 経過時間を進める。ホストのフレーム周期で送る。
    Tick(Duration),
}

#[derive(Debug, Default, Clone, Copy)]
pub struct Menu;

impl Reducer for Menu {
    type State = MenuState;
    type Action = MenuAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        if state.disabled
            && !matches!(
                action,
                MenuAction::SetDisabled(_)
                    | MenuAction::Dismiss
                    | MenuAction::Open
                    | MenuAction::Close
                    | MenuAction::Tick(_)
            )
        {
            return Effect::none();
        }
        match action {
            MenuAction::SetActive(index) => state.active = index,
            MenuAction::ClearHover => state.hovered = None,
            MenuAction::SetDisabled(disabled) => {
                state.disabled = disabled;
                if disabled {
                    state.hovered = None;
                    state.active = None;
                    state.focused = None;
                }
            }
            MenuAction::Select(index) => state.select(index),
            MenuAction::AddItem(label) => state.items.push(MenuItemData::new(label)),
            MenuAction::Key(key) => return state.handle_key(key),
            MenuAction::Hover { level, index } => {
                state.hovered = Some(index);
                state.hover(level, index);
            }
            MenuAction::Activate { level, index } => {
                state.open_submenu.truncate(level);
                state.activate(index);
            }
            MenuAction::ClearTypeahead => state.typeahead.clear(),
            MenuAction::Dismiss => state.dismiss(),
            MenuAction::Open => state.set_open(true),
            MenuAction::Close => state.set_open(false),
            MenuAction::Tick(dt) => {
                state.tick(dt);
            }
            MenuAction::Scroll(action) => {
                return ScrollView
                    .reduce(&mut state.scroll, action)
                    .map(MenuAction::Scroll);
            }
        }
        Effect::none()
    }
}
