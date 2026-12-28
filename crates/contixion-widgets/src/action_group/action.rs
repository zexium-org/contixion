use contixion_core::{Effect, Reducer};
use contixion_input::{Key, Modifiers};

use super::state::ActionGroupState;
use crate::action_button::ActionButtonAction;
use crate::selection::SelectionAction;

#[derive(Debug, Clone, Copy)]
pub(super) enum Step {
    Next,
    Prev,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActionGroupAction {
    /// 項目の hover / active / focus。選択に関わる `ToggleSelected` と `Click` は無視する。
    Item {
        index: usize,
        action: ActionButtonAction,
    },
    /// 項目の押下。選択規則は `SelectionAction::Click`。
    Select {
        index: usize,
        modifiers: Modifiers,
    },
    SelectAll,
    Clear,
    Key(Key),
    /// overflow ボタンの押下。`collapse` で有効なときだけメニューを開閉する。
    ToggleOverflowMenu,
    /// メニューを閉じる要求 (SDD `dismiss` / `menu.dismiss`)。開いているときだけ閉じる。
    DismissOverflowMenu,
}

#[derive(Debug, Default, Clone, Copy)]
pub struct ActionGroup;

impl Reducer for ActionGroup {
    type State = ActionGroupState;
    type Action = ActionGroupAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        if state.is_disabled && !matches!(action, ActionGroupAction::DismissOverflowMenu) {
            return Effect::none();
        }
        match action {
            ActionGroupAction::Item { index, action } => state.forward(index, action),
            ActionGroupAction::Select { index, modifiers } => state.select(index, modifiers),
            ActionGroupAction::SelectAll => {
                let order = state.enabled_indexes();
                state.selection.apply(SelectionAction::SelectAll, &order);
            }
            ActionGroupAction::Clear => {
                let order = state.enabled_indexes();
                state.selection.apply(SelectionAction::Clear, &order);
            }
            ActionGroupAction::Key(key) => state.handle_key(key),
            ActionGroupAction::ToggleOverflowMenu => {
                // 判定済みで全部収まるときはボタンが無いので開かない。
                if state.shows_overflow_button() {
                    state.is_menu_open = !state.is_menu_open;
                }
            }
            ActionGroupAction::DismissOverflowMenu => {
                if state.is_overflow_collapse() {
                    state.is_menu_open = false;
                }
            }
        }
        Effect::none()
    }
}
