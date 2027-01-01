use crate::scroll_view::{ScrollView, ScrollViewAction};
use crate::selection::SelectionAction;
use crate::virtual_list::{FocusMove, moved_focus};
use contixion_core::{Effect, Reducer};
use contixion_input::Modifiers;

use super::state::{TreeRowMeta, TreeViewState};

#[derive(Debug, Clone, PartialEq)]
pub enum TreeViewAction {
    Toggle(u64),
    Expand(u64),
    Collapse(u64),
    Click { id: u64, modifiers: Modifiers },
    Focus(FocusMove),
    SetHovered(Option<u64>),
    SetActive(Option<u64>),
    Left,
    Right,
    Activate,
    SetRows(Vec<TreeRowMeta>),
    Scroll(ScrollViewAction),
}

#[derive(Debug, Default, Clone, Copy)]
pub struct TreeView;

impl Reducer for TreeView {
    type State = TreeViewState;
    type Action = TreeViewAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            TreeViewAction::Toggle(id) => {
                if state.is_expanded(id) {
                    state.collapse(id);
                } else {
                    state.expand(id);
                }
            }
            TreeViewAction::Expand(id) => state.expand(id),
            TreeViewAction::Collapse(id) => state.collapse(id),
            TreeViewAction::Click { id, modifiers } => {
                if state.index_of(id).is_some() {
                    state.focused = Some(id);
                    let order = state.order();
                    state
                        .selection
                        .apply(SelectionAction::Click { key: id, modifiers }, &order);
                }
            }
            TreeViewAction::Focus(step) => {
                let next = moved_focus(state.focused_index(), state.rows.len(), step);
                state.focus_index(next);
            }
            TreeViewAction::SetHovered(id) => {
                state.hovered = id.filter(|&id| state.index_of(id).is_some());
            }
            TreeViewAction::SetActive(id) => {
                state.active = id.filter(|&id| state.index_of(id).is_some());
            }
            TreeViewAction::Left => state.left(),
            TreeViewAction::Right => state.right(),
            TreeViewAction::Activate => {
                if let Some(id) = state.focused {
                    let order = state.order();
                    state.selection.apply(SelectionAction::Toggle(id), &order);
                }
            }
            TreeViewAction::SetRows(rows) => {
                state.rows = rows;
                if state.focused_index().is_none() {
                    state.focused = None;
                }
                state.hovered = state.hovered.filter(|&id| state.index_of(id).is_some());
                state.active = state.active.filter(|&id| state.index_of(id).is_some());
            }
            TreeViewAction::Scroll(action) => {
                let _ = ScrollView.reduce(&mut state.scroll, action);
            }
        }
        Effect::none()
    }
}
