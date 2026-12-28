use crate::common::{Size, resolve_length_or};
use crate::num::usize_f32;
use crate::scroll_view::{ScrollAxes, ScrollPart, ScrollView, ScrollViewAction, ScrollViewState};
use crate::selection::{Selection, SelectionMode};
use crate::tokens::{Scale, Theme, token_by_name};
use crate::view::{self, View};
use crate::virtual_list::{OVERSCAN, row_rect, spacer_heights, visible_range};
use accesskit::{Node, Role};
use contixion_core::Reducer;
use contixion_design_data::components::TreeViewOptions;
use contixion_icons::IconName;
use std::collections::BTreeSet;
use std::ops::{Deref, DerefMut};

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

    pub(super) fn index_of(&self, id: u64) -> Option<usize> {
        self.rows.iter().position(|row| row.id == id)
    }

    pub(super) fn focused_index(&self) -> Option<usize> {
        self.focused.and_then(|id| self.index_of(id))
    }

    pub(super) fn order(&self) -> Vec<u64> {
        self.rows.iter().map(|row| row.id).collect()
    }

    fn is_expandable(&self, id: u64) -> bool {
        self.rows.iter().any(|row| row.id == id && row.expandable)
    }

    pub(super) fn expand(&mut self, id: u64) {
        if self.is_expandable(id) {
            self.expanded.insert(id);
        }
    }

    /// `id` を畳む。`focused` が子孫なら `id` へ移す。
    pub(super) fn collapse(&mut self, id: u64) {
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

    pub(super) fn focus_index(&mut self, index: Option<usize>) {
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

    pub(super) fn left(&mut self) {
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

    pub(super) fn right(&mut self) {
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
