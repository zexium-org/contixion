//! 仮想化リストのホスト: スクロールの配送、木の平坦化、行ドラッグ。

use std::collections::BTreeSet;

use contixion_core::Reducer;
use contixion_input::Key;
use contixion_layout::Layout;

use crate::item::virtual_scroll_tag;
use crate::tokens::Scale;
use crate::widget::SlotKey;
use crate::widgets::host::{DragPayload, DragSession, move_item};
use crate::widgets::view::Built;
use crate::widgets::{
    FocusMove, ListView, ListViewAction, ListViewState, Modifiers, ScrollView, ScrollViewAction,
    ScrollViewState, Table, TableAction, TableState, TreeRowMeta, TreeView, TreeViewAction,
    TreeViewState,
};

/// スクロールを内包する仮想化リスト (一覧・木・表)。
pub trait VirtualScroll {
    fn scroll_state(&self) -> &ScrollViewState;
    fn scroll_state_mut(&mut self) -> &mut ScrollViewState;
    fn scroll(&mut self, action: ScrollViewAction);

    /// スムーズスクロールを経過時間だけ進める。まだ滑走中なら真。
    /// モーション設定はホストの設定へ同期するため、所有者の結線は不要。
    fn tick_scroll(
        &mut self,
        dt: std::time::Duration,
        preference: contixion_widgets_core::MotionPreference,
    ) -> bool {
        let state = self.scroll_state_mut();
        state.set_motion_preference(preference);
        state.tick(dt)
    }

    /// スムーズスクロールの滑走中か。
    fn scroll_animating(&self) -> bool {
        self.scroll_state().animating()
    }
}

macro_rules! impl_virtual_scroll {
    ($state:ty, $reducer:ident, $action:ident) => {
        impl VirtualScroll for $state {
            fn scroll_state(&self) -> &ScrollViewState {
                &self.scroll
            }

            fn scroll_state_mut(&mut self) -> &mut ScrollViewState {
                &mut self.scroll
            }

            fn scroll(&mut self, action: ScrollViewAction) {
                let _ = $reducer.reduce(self, $action::Scroll(action));
            }
        }
    };
}

impl_virtual_scroll!(ListViewState, ListView, ListViewAction);
impl_virtual_scroll!(TreeViewState, TreeView, TreeViewAction);
impl_virtual_scroll!(TableState, Table, TableAction);

impl VirtualScroll for ScrollViewState {
    fn scroll_state(&self) -> &ScrollViewState {
        self
    }

    fn scroll_state_mut(&mut self) -> &mut ScrollViewState {
        self
    }

    fn scroll(&mut self, action: ScrollViewAction) {
        let _ = ScrollView.reduce(self, action);
    }
}

/// 行の操作の後に、ホストがすべき後続処理。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Followup {
    None,
    /// 木の可視行を、開閉の状態から作り直す (`flatten_tree`)。
    Reflow,
}

/// 行を選ぶ仮想化リスト。行は `id` で指す (一覧と表は添字)。
pub trait Rows: VirtualScroll {
    fn click(&mut self, id: u64, modifiers: Modifiers) -> Followup;

    /// 開閉記号の押下。
    fn toggle(&mut self, _id: u64) -> Followup {
        Followup::None
    }

    /// フォーカス中のキー。消費しなければ `None`。
    fn key(&mut self, _key: Key) -> Option<Followup> {
        None
    }

    /// フォーカス行が見えるようにスクロールする。
    fn reveal(&mut self, _scale: Scale) {}

    fn hover(&mut self, _id: Option<u64>) {}

    fn press(&mut self, _id: Option<u64>) {}
}

const fn focus_step(key: Key) -> Option<FocusMove> {
    match key {
        Key::ArrowUp => Some(FocusMove::Up),
        Key::ArrowDown => Some(FocusMove::Down),
        Key::Home => Some(FocusMove::Home),
        Key::End => Some(FocusMove::End),
        _ => None,
    }
}

const fn is_activation(key: Key) -> bool {
    matches!(key, Key::Enter | Key::Character(' '))
}

impl Rows for ListViewState {
    fn click(&mut self, id: u64, modifiers: Modifiers) -> Followup {
        if let Ok(index) = usize::try_from(id) {
            let _ = ListView.reduce(self, ListViewAction::Click { index, modifiers });
        }
        Followup::None
    }

    fn key(&mut self, key: Key) -> Option<Followup> {
        let action = match (focus_step(key), is_activation(key)) {
            (Some(step), _) => ListViewAction::Focus(step),
            (None, true) => ListViewAction::Activate,
            (None, false) => return None,
        };
        let _ = ListView.reduce(self, action);
        Some(Followup::None)
    }

    fn reveal(&mut self, scale: Scale) {
        self.reveal_focused(scale);
    }
}

impl Rows for TableState {
    fn click(&mut self, id: u64, modifiers: Modifiers) -> Followup {
        if let Ok(row) = usize::try_from(id) {
            let _ = Table.reduce(self, TableAction::Click { row, modifiers });
        }
        Followup::None
    }
}

impl Rows for TreeViewState {
    fn click(&mut self, id: u64, modifiers: Modifiers) -> Followup {
        let _ = TreeView.reduce(self, TreeViewAction::Click { id, modifiers });
        Followup::None
    }

    fn toggle(&mut self, id: u64) -> Followup {
        let _ = TreeView.reduce(self, TreeViewAction::Toggle(id));
        Followup::Reflow
    }

    fn key(&mut self, key: Key) -> Option<Followup> {
        let action = match (focus_step(key), key) {
            (Some(step), _) => TreeViewAction::Focus(step),
            (None, Key::ArrowLeft) => TreeViewAction::Left,
            (None, Key::ArrowRight) => TreeViewAction::Right,
            _ if is_activation(key) => TreeViewAction::Activate,
            _ => return None,
        };
        let _ = TreeView.reduce(self, action);
        Some(Followup::Reflow)
    }

    fn reveal(&mut self, scale: Scale) {
        self.reveal_focused(scale);
    }

    fn hover(&mut self, id: Option<u64>) {
        let _ = TreeView.reduce(self, TreeViewAction::SetHovered(id));
    }

    fn press(&mut self, id: Option<u64>) {
        let _ = TreeView.reduce(self, TreeViewAction::SetActive(id));
    }
}

/// 仮想化リストの窓と内容の寸法を測って、各リストのスクロール状態へ送る。
pub fn measure_rows<'a, S: SlotKey>(
    lists: impl IntoIterator<Item = (S, &'a mut dyn VirtualScroll)>,
    built: &Built,
    layout: &Layout,
    sf: f32,
) {
    for (slot, list) in lists {
        let measured = ScrollViewAction::measured(
            &built.tree,
            layout,
            &built.targets,
            move |part| virtual_scroll_tag(slot, part),
            sf,
        );
        if let Some(action) = measured {
            list.scroll(action);
        }
    }
}

/// 節点 `0..nodes` の木を `expanded` に従って前順に平坦化する。節点 `i` の子は `fanout * i + 1..=fanout * i + fanout` (`nodes` 未満)。
#[must_use]
pub fn flatten_tree(expanded: &BTreeSet<u64>, nodes: u64, fanout: u64) -> Vec<TreeRowMeta> {
    let mut rows = Vec::new();
    let mut stack = vec![(0_u64, 0_usize)];
    while let Some((id, depth)) = stack.pop() {
        let first = fanout * id + 1;
        let expandable = first < nodes;
        rows.push(TreeRowMeta {
            id,
            depth,
            expandable,
        });
        if expandable && expanded.contains(&id) {
            let end = (first + fanout).min(nodes);
            stack.extend((first..end).rev().map(|child| (child, depth + 1)));
        }
    }
    rows
}

/// 行ドラッグの解放結果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Release {
    /// 閾値を超えずに離した。
    Click,
    /// ドラッグとして離した。
    Dropped(DragPayload),
}

/// 行の押下から解放までの内部ドラッグ。
#[derive(Debug, Default)]
pub struct RowDrag {
    session: Option<DragSession>,
}

impl RowDrag {
    /// 行 `item` の押下でドラッグの候補を作る。`threshold` は `pointer` と同じ単位。
    pub fn begin(&mut self, kind: u32, item: usize, pointer: [f32; 2], threshold: f32) {
        self.session = u64::try_from(item)
            .ok()
            .map(|tag| DragSession::new(DragPayload { kind, tag }, pointer, threshold));
    }

    /// 候補またはドラッグ中か。
    #[must_use]
    pub const fn pending(&self) -> bool {
        self.session.is_some()
    }

    /// 閾値を超えてドラッグ中か。
    #[must_use]
    pub fn active(&self) -> bool {
        self.session.is_some_and(|session| session.is_active())
    }

    /// ドラッグ中の荷。
    #[must_use]
    pub fn payload(&self) -> Option<DragPayload> {
        self.session
            .filter(DragSession::is_active)
            .map(|session| session.payload())
    }

    /// ポインタの移動を伝える。ドラッグ中なら荷の種別を返す。
    pub fn moved(&mut self, pointer: [f32; 2]) -> Option<u32> {
        let session = self.session.as_mut()?;
        session.moved(pointer).then(|| session.payload().kind)
    }

    /// 解放してドラッグを終える。候補が無ければ `None`。
    pub fn finish(&mut self) -> Option<Release> {
        let session = self.session.take()?;
        Some(if session.is_active() {
            Release::Dropped(session.payload())
        } else {
            Release::Click
        })
    }
}

/// 行 `from` を、行 `target` の位置へ移す。下へ運ぶときは、その行の後ろへ入れる。
pub fn reorder<T>(order: &mut [T], from: u64, target: usize) {
    let Ok(from) = usize::try_from(from) else {
        return;
    };
    let gap = if target <= from { target } else { target + 1 };
    let _ = move_item(order, from, gap);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flatten_follows_expansion() {
        let collapsed = flatten_tree(&BTreeSet::new(), 10, 4);
        assert_eq!(collapsed.len(), 1);
        let opened = flatten_tree(&BTreeSet::from([0]), 10, 4);
        assert_eq!(
            opened.iter().map(|row| row.id).collect::<Vec<_>>(),
            [0, 1, 2, 3, 4]
        );
        assert!(opened.get(1).is_some_and(|row| row.expandable));
        assert!(opened.get(4).is_some_and(|row| !row.expandable));
    }

    #[test]
    fn drag_starts_beyond_threshold() {
        let mut drag = RowDrag::default();
        drag.begin(1, 3, [0.0, 0.0], 4.0);
        assert_eq!(drag.moved([1.0, 1.0]), None);
        assert_eq!(drag.moved([10.0, 0.0]), Some(1));
        assert!(matches!(drag.finish(), Some(Release::Dropped(_))));
        assert_eq!(drag.finish(), None);
    }

    #[test]
    fn reorder_moves_behind_target_when_going_down() {
        let mut order = vec![0, 1, 2, 3];
        reorder(&mut order, 0, 2);
        assert_eq!(order, [1, 2, 0, 3]);
    }
}
