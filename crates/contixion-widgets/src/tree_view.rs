//! `TreeView` ウィジェット (SDD 準拠)。ホストが平坦化した可視行だけを受け取り、`visible_range` の行だけを生成する (D5)。
//!
//! 選択方式は `selection` が保持し、`options.selection_mode` は使わない (SDD に `None` がない)。`options` の他の項目は未対応。
//!
//! 状態: `expanded` は展開中の id、`rows` は可視行 (`SetRows` で更新)、`selection` は id の選択、`focused` は id。
//! `expanded` と `selection` は行が不可視になっても保持する。範囲選択と全選択の対象は `rows` (可視行) のみ。
//!
//! ホストは展開状態が変わる Action (`Toggle`, `Expand`, `Collapse`, `Left`, `Right`) の後に `expanded` から
//! 可視行を平坦化し直して `SetRows` を送る。`Left` と `Right` は直前の `rows` に対して動く。
//!
//! 寸法: 行高は `tree-view-minimum-height`、最小幅は `tree-view-minimum-width`、階層の字下げは `tree-view-level-increment`、
//! 開閉記号の領域は `tree-view-disclosure-indicator-width`。選択面は `tree-view-selected-row-background-default`。
//!
//! アクセシビリティ: 範囲外の行はツリーに含まれない。`item_node` が `level` (深さ)、`expanded`、`position_in_set` と
//! `size_of_set` (どちらも可視行に対する値) を出力する。

use std::collections::BTreeSet;
use std::ops::{Deref, DerefMut};

use crate::tokens::{Scale, Theme, token_by_name};
use accesskit::{Node, Role};
use contixion_core::{Effect, Reducer};
use contixion_design_data::components::TreeViewOptions;
use contixion_icons::IconName;
use contixion_input::Modifiers;

use crate::common::{Size, resolve_length_or};
use crate::num::usize_f32;
use crate::scroll_view::{ScrollAxes, ScrollPart, ScrollView, ScrollViewAction, ScrollViewState};
use crate::selection::{Selection, SelectionAction, SelectionMode};
use crate::view::{self, View};
use crate::virtual_list::{
    FocusMove, OVERSCAN, moved_focus, row_rect, spacer_heights, visible_range,
};

/// 可視行 1 件の構造。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TreeRowMeta {
    pub id: u64,
    /// 根の子が 0。
    pub depth: usize,
    pub expandable: bool,
}

/// `view_with` が `View::target` に付ける部位。`tag` の値はホストが決める。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TreeViewPart {
    Row(u64),
    /// 行の開閉記号。押下で `Toggle` を送る。
    Disclosure(u64),
    Scroll(ScrollPart),
}

#[derive(Debug, Clone, PartialEq)]
pub struct TreeViewState {
    pub options: TreeViewOptions,
    pub expanded: BTreeSet<u64>,
    pub selection: Selection<u64>,
    pub focused: Option<u64>,
    pub hovered: Option<u64>,
    pub active: Option<u64>,
    pub rows: Vec<TreeRowMeta>,
    pub scroll: ScrollViewState,
}

impl Deref for TreeViewState {
    type Target = TreeViewOptions;
    fn deref(&self) -> &Self::Target {
        &self.options
    }
}

impl DerefMut for TreeViewState {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.options
    }
}

impl TreeViewState {
    #[must_use]
    pub fn new(selects: SelectionMode) -> Self {
        Self {
            options: TreeViewOptions::default(),
            expanded: BTreeSet::new(),
            selection: Selection::new(selects),
            focused: None,
            hovered: None,
            active: None,
            rows: Vec::new(),
            scroll: ScrollViewState::new(ScrollAxes::Vertical),
        }
    }

    #[must_use]
    pub fn with_row(mut self, row: TreeRowMeta) -> Self {
        self.rows.push(row);
        self
    }

    #[must_use]
    pub fn with_rows(mut self, rows: impl IntoIterator<Item = TreeRowMeta>) -> Self {
        self.rows = rows.into_iter().collect();
        self
    }

    #[must_use]
    pub fn with_expanded(mut self, ids: impl IntoIterator<Item = u64>) -> Self {
        self.expanded = ids.into_iter().collect();
        self
    }

    #[must_use]
    pub fn with_selection(mut self, selection: Selection<u64>) -> Self {
        self.selection = selection;
        self
    }

    #[must_use]
    pub fn with_selection_mode(mut self, mode: SelectionMode) -> Self {
        self.selection.set_mode(mode);
        self
    }

    fn length(name: &str, scale: Scale, fallback: f32) -> f32 {
        resolve_length_or(token_by_name(name), Theme::Light, scale, fallback)
    }

    #[must_use]
    pub fn row_height(scale: Scale) -> f32 {
        Self::length("tree-view-minimum-height", scale, 40.0)
    }

    #[must_use]
    pub fn min_width(scale: Scale) -> f32 {
        Self::length("tree-view-minimum-width", scale, 160.0)
    }

    #[must_use]
    pub fn is_expanded(&self, id: u64) -> bool {
        self.expanded.contains(&id)
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::Tree
    }

    #[must_use]
    pub fn accesskit_node(&self) -> Node {
        let mut node = Node::new(Role::Tree);
        node.set_size_of_set(self.rows.len());
        node
    }

    /// 可視行 `index` の node。`position_in_set` は 0 起点。
    #[must_use]
    pub fn item_node(&self, index: usize) -> Option<Node> {
        let row = self.rows.get(index)?;
        let mut node = Node::new(Role::TreeItem);
        node.set_level(row.depth);
        node.set_position_in_set(index);
        node.set_size_of_set(self.rows.len());
        if row.expandable {
            node.set_expanded(self.is_expanded(row.id));
        }
        if self.selection.mode() != SelectionMode::None {
            node.set_selected(self.selection.contains(&row.id));
        }
        Some(node)
    }

    fn index_of(&self, id: u64) -> Option<usize> {
        self.rows.iter().position(|row| row.id == id)
    }

    fn focused_index(&self) -> Option<usize> {
        self.focused.and_then(|id| self.index_of(id))
    }

    fn order(&self) -> Vec<u64> {
        self.rows.iter().map(|row| row.id).collect()
    }

    fn is_expandable(&self, id: u64) -> bool {
        self.rows.iter().any(|row| row.id == id && row.expandable)
    }

    fn expand(&mut self, id: u64) {
        if self.is_expandable(id) {
            self.expanded.insert(id);
        }
    }

    /// `id` を畳む。`focused` が子孫なら `id` へ移す。
    fn collapse(&mut self, id: u64) {
        let Some(index) = self.index_of(id) else {
            return;
        };
        self.expanded.remove(&id);
        let depth = self.rows.get(index).map_or(0, |row| row.depth);
        let hidden_focus = self.focused_index().is_some_and(|focus| {
            focus > index
                && self
                    .rows
                    .get(index + 1..=focus)
                    .is_some_and(|span| span.iter().all(|row| row.depth > depth))
        });
        if hidden_focus {
            self.focused = Some(id);
        }
    }

    fn focus_index(&mut self, index: Option<usize>) {
        if let Some(row) = index.and_then(|index| self.rows.get(index)) {
            self.focused = Some(row.id);
        }
    }

    /// 一段上の階層で直前の行 (親)。
    fn parent_index(&self, index: usize) -> Option<usize> {
        let depth = self.rows.get(index)?.depth;
        self.rows
            .get(..index)?
            .iter()
            .rposition(|row| row.depth < depth)
    }

    fn left(&mut self) {
        let Some(index) = self.focused_index() else {
            return;
        };
        let Some(&TreeRowMeta { id, expandable, .. }) = self.rows.get(index) else {
            return;
        };
        if expandable && self.is_expanded(id) {
            self.collapse(id);
        } else {
            let parent = self.parent_index(index);
            self.focus_index(parent);
        }
    }

    fn right(&mut self) {
        let Some(index) = self.focused_index() else {
            return;
        };
        let Some(&TreeRowMeta {
            id,
            depth,
            expandable,
        }) = self.rows.get(index)
        else {
            return;
        };
        if !expandable {
            return;
        }
        if !self.is_expanded(id) {
            self.expand(id);
        } else if self
            .rows
            .get(index + 1)
            .is_some_and(|next| next.depth > depth)
        {
            self.focus_index(Some(index + 1));
        }
    }

    /// `focused` の行を窓へ入れる。窓の寸法は直前の `Measured` による。
    pub fn reveal_focused(&mut self, scale: Scale) {
        if let Some(index) = self.focused_index() {
            let rect = row_rect(index, Self::row_height(scale), self.scroll.viewport[0]);
            let _ = ScrollView.reduce(&mut self.scroll, ScrollViewAction::ScrollIntoView { rect });
        }
    }

    /// 大きさ `size` の窓へ `visible_range` の行だけを置く。`label` は id の文字、`tag` は部位ごとの `View::target`。
    #[must_use]
    pub fn view_with(
        &self,
        theme: Theme,
        scale: Scale,
        size: [f32; 2],
        label: impl Fn(u64) -> String,
        tag: impl Fn(TreeViewPart) -> u32,
    ) -> View {
        let width = size[0].max(Self::min_width(scale));
        let height = size[1];
        let row_height = Self::row_height(scale);
        let range = visible_range(
            self.scroll.offset[1],
            height,
            row_height,
            self.rows.len(),
            OVERSCAN,
        );
        let (top, bottom) = spacer_heights(&range, row_height, self.rows.len());
        let font = view::font(Size::M, scale);
        let color = view::content_color(theme, scale, false);
        let subdued = view::subdued_color(theme, scale);
        let selected_fill =
            view::token_color("tree-view-selected-row-background-default", theme, scale);
        let hover_fill = view::token_color("tree-view-row-background-hover", theme, scale);
        let selected_hover_fill =
            view::token_color("tree-view-selected-row-background-hover", theme, scale);
        let press_fill = view::gray(200, theme, scale);
        let focus_color = view::token_color("focus-indicator-color", theme, scale);
        let increment = Self::length("tree-view-level-increment", scale, 16.0);
        let indicator = Self::length("tree-view-disclosure-indicator-width", scale, 34.0);
        let rows = self.rows.get(range).unwrap_or_default().iter().map(
            |&TreeRowMeta {
                 id,
                 depth,
                 expandable,
             }| {
                let mark = if expandable {
                    View::icon(
                        if self.is_expanded(id) {
                            IconName::ChevronDown
                        } else {
                            IconName::ChevronRight
                        },
                        font,
                        subdued,
                    )
                } else {
                    View::empty()
                };
                let row = View::row()
                    .size(width, row_height)
                    .pad(usize_f32(depth) * increment, 0.0, 0.0, 0.0)
                    .align_center()
                    .fill(
                        match (
                            self.active == Some(id),
                            self.selection.contains(&id),
                            self.hovered == Some(id),
                        ) {
                            (true, _, _) => press_fill,
                            (_, true, true) => selected_hover_fill,
                            (_, true, false) => selected_fill,
                            (_, false, true) => hover_fill,
                            _ => view::CLEAR,
                        },
                    )
                    .target(tag(TreeViewPart::Row(id)))
                    .with(
                        View::row()
                            .size(indicator, row_height)
                            .align_center()
                            .justify_center()
                            .target(tag(TreeViewPart::Disclosure(id)))
                            .with(mark),
                    )
                    .with(View::text(label(id), font, 400.0, color));
                if self.focused == Some(id) {
                    row.border(2.0, focus_color)
                } else {
                    row
                }
            },
        );
        let content = View::column()
            .with(View::boxed().size(width, top))
            .with_all(rows)
            .with(View::boxed().size(width, bottom));
        self.scroll
            .view_with(theme, scale, [width, height], content, |part| {
                tag(TreeViewPart::Scroll(part))
            })
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum TreeViewAction {
    /// 開閉の反転 (開閉記号の押下)。
    Toggle(u64),
    Expand(u64),
    Collapse(u64),
    /// 行の押下。`Selection` の規則に従い、`focused` を行へ移す。
    Click {
        id: u64,
        modifiers: Modifiers,
    },
    Focus(FocusMove),
    /// 可視行でなければ `None` にする。
    SetHovered(Option<u64>),
    /// 可視行でなければ `None` にする。
    SetActive(Option<u64>),
    /// 展開中なら畳む。畳めなければ親へ移る。
    Left,
    /// 畳まれていれば展開する。展開済みなら先頭の子へ移る。
    Right,
    /// `focused` の行の選択を反転する (Enter / Space)。
    Activate,
    /// ホストが平坦化した可視行。`focused` が可視行になければ外す。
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

#[cfg(test)]
mod tests {
    use super::*;

    /// 木: 1(2(4, 5), 3)。`expanded` に応じて平坦化する。
    const TREE: [(u64, u64, bool); 5] = [
        (1, 0, true),
        (2, 1, true),
        (4, 2, false),
        (5, 2, false),
        (3, 1, false),
    ];

    fn flatten(expanded: &BTreeSet<u64>) -> Vec<TreeRowMeta> {
        fn walk(parent: u64, depth: usize, expanded: &BTreeSet<u64>, out: &mut Vec<TreeRowMeta>) {
            for &(id, _, expandable) in TREE.iter().filter(|&&(_, owner, _)| owner == parent) {
                out.push(TreeRowMeta {
                    id,
                    depth,
                    expandable,
                });
                if expanded.contains(&id) {
                    walk(id, depth + 1, expanded, out);
                }
            }
        }
        let mut rows = Vec::new();
        walk(0, 0, expanded, &mut rows);
        rows
    }

    /// 操作ごとにホストと同じく平坦化し直して `SetRows` を送る。
    fn run(actions: &[TreeViewAction]) -> TreeViewState {
        let mut state = TreeViewState::new(SelectionMode::Multiple);
        let rows = flatten(&state.expanded);
        let _ = TreeView.reduce(&mut state, TreeViewAction::SetRows(rows));
        for action in actions {
            let _ = TreeView.reduce(&mut state, action.clone());
            let rows = flatten(&state.expanded);
            let _ = TreeView.reduce(&mut state, TreeViewAction::SetRows(rows));
        }
        state
    }

    fn ids(state: &TreeViewState) -> Vec<u64> {
        state.rows.iter().map(|row| row.id).collect()
    }

    fn click(id: u64) -> TreeViewAction {
        TreeViewAction::Click {
            id,
            modifiers: Modifiers::default(),
        }
    }

    use FocusMove::{Down, End, Home, Up};
    use TreeViewAction::{Collapse, Expand, Focus, Left, Right, Toggle};

    /// (名前, Action 列, 可視行の id, `focused`)。
    type Case = (&'static str, Vec<TreeViewAction>, Vec<u64>, Option<u64>);

    #[test]
    fn key_table() {
        let cases: [Case; 14] = [
            ("初期は根の子だけ", vec![], vec![1], None),
            ("Expand で子が現れる", vec![Expand(1)], vec![1, 2, 3], None),
            ("葉は展開しない", vec![Expand(3)], vec![1], None),
            ("Toggle は反転", vec![Toggle(1), Toggle(1)], vec![1], None),
            (
                "Right は畳まれた行を展開",
                vec![Focus(Down), Right],
                vec![1, 2, 3],
                Some(1),
            ),
            (
                "Right は展開済みなら先頭の子へ",
                vec![Focus(Down), Right, Right],
                vec![1, 2, 3],
                Some(2),
            ),
            (
                "Left は展開中の行を畳む",
                vec![Focus(Down), Right, Left],
                vec![1],
                Some(1),
            ),
            (
                "Left は畳めなければ親へ",
                vec![Expand(1), Focus(Down), Focus(Down), Left],
                vec![1, 2, 3],
                Some(1),
            ),
            (
                "根で Left は動かない",
                vec![Focus(Down), Left],
                vec![1],
                Some(1),
            ),
            (
                "葉で Right は動かない",
                vec![Expand(1), Focus(End), Right],
                vec![1, 2, 3],
                Some(3),
            ),
            (
                "子孫にフォーカスがある行を畳むと親へ移る",
                vec![Expand(1), Expand(2), click(4), Collapse(1)],
                vec![1],
                Some(1),
            ),
            (
                "矢印は端で止まる",
                vec![
                    Expand(1),
                    Focus(Down),
                    Focus(Up),
                    Focus(Up),
                    Focus(End),
                    Focus(Down),
                ],
                vec![1, 2, 3],
                Some(3),
            ),
            (
                "Home は先頭",
                vec![Expand(1), Focus(End), Focus(Home)],
                vec![1, 2, 3],
                Some(1),
            ),
            (
                "展開状態は不可視になっても保持する",
                vec![Expand(1), Expand(2), Collapse(1), Expand(1)],
                vec![1, 2, 4, 5, 3],
                None,
            ),
        ];
        for (name, actions, rows, focused) in cases {
            let state = run(&actions);
            assert_eq!(ids(&state), rows, "{name}");
            assert_eq!(state.focused, focused, "{name}");
        }
    }

    #[test]
    fn selection_survives_collapse_and_ranges_over_visible_rows() {
        let state = run(&[
            TreeViewAction::Expand(1),
            click(2),
            TreeViewAction::Click {
                id: 3,
                modifiers: Modifiers {
                    shift: true,
                    ..Modifiers::default()
                },
            },
        ]);
        let selected: Vec<u64> = state.selection.selected().iter().copied().collect();
        assert_eq!(selected, [2, 3]);
        let state = run(&[Expand(1), click(2), Collapse(1)]);
        assert!(state.selection.contains(&2));
    }

    #[test]
    fn set_rows_drops_a_missing_focus() {
        let mut state = run(&[Expand(1), click(2)]);
        let _ = TreeView.reduce(&mut state, TreeViewAction::SetRows(Vec::new()));
        assert_eq!(state.focused, None);
    }

    #[test]
    fn accessibility_reports_level_expansion_and_position() {
        let state = run(&[Expand(1), Expand(2), click(4)]);
        let node = |index| state.item_node(index);
        let root = node(0);
        assert_eq!(root.as_ref().map(Node::role), Some(Role::TreeItem));
        assert_eq!(root.as_ref().and_then(Node::is_expanded), Some(true));
        let leaf = node(2);
        assert_eq!(leaf.as_ref().and_then(Node::level), Some(2));
        assert_eq!(leaf.as_ref().and_then(Node::position_in_set), Some(2));
        assert_eq!(leaf.as_ref().and_then(Node::size_of_set), Some(5));
        assert_eq!(leaf.as_ref().and_then(Node::is_expanded), None);
        assert_eq!(leaf.as_ref().and_then(Node::is_selected), Some(true));
        assert!(node(5).is_none());
        assert_eq!(state.accesskit_node().size_of_set(), Some(5));
    }
}
