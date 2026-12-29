//! `ListView` ウィジェット (SDD 準拠)。固定行高の仮想化リスト。
//!
//! 選択方式は `selection` が保持し、`options.selection_mode` は使わない。`options.is_quiet` と `items` は未対応。
//!
//! 行数 `row_count` は状態が持ち、行の文字は描画時に `label(index)` で得る。生成するノードは `visible_range` の行だけ (D5)。
//! 選択は `Selection<usize>`、フォーカスは `focused` が所有し、行の見た目は描画時に導出する。
//!
//! 寸法: 行高は `list-view-minimum-height`、最小幅は `list-view-minimum-width`、行の右余白は `list-view-end-edge-to-content`、
//! 選択面の角丸は `list-view-item-top-corner-radius`。
//!
//! キー操作は `Focus` (Arrow / Home / End)、`Activate` (Enter / Space) へホストが変換する。`Focus` の後はホストが
//! `reveal_focused` を呼ぶ (`MenuState::reveal_focused` と同じ規則)。

use std::ops::{Deref, DerefMut};

use crate::tokens::{Scale, Theme, token_by_name};
use accesskit::{Node, Role};
use contixion_core::{Effect, Reducer};
use contixion_design_data::components::ListViewOptions;
use contixion_input::Modifiers;

use crate::common::{Size, resolve_length_or};
use crate::scroll_view::{ScrollAxes, ScrollPart, ScrollView, ScrollViewAction, ScrollViewState};
use crate::selection::{Selection, SelectionAction, SelectionMode};
use crate::view::{self, View};
use crate::virtual_list::{
    FocusMove, OVERSCAN, moved_focus, row_rect, spacer_heights, visible_range,
};

/// `view_with` が `View::target` に付ける部位。`tag` の値はホストが決める。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ListViewPart {
    Row(usize),
    Scroll(ScrollPart),
}

#[derive(Debug, Clone, PartialEq)]
pub struct ListViewState {
    pub options: ListViewOptions,
    pub row_count: usize,
    pub selection: Selection<usize>,
    pub focused: Option<usize>,
    pub scroll: ScrollViewState,
}

impl Deref for ListViewState {
    type Target = ListViewOptions;
    fn deref(&self) -> &Self::Target {
        &self.options
    }
}

impl DerefMut for ListViewState {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.options
    }
}

impl ListViewState {
    #[must_use]
    pub fn new(row_count: usize, selects: SelectionMode) -> Self {
        Self {
            options: ListViewOptions::default(),
            row_count,
            selection: Selection::new(selects),
            focused: None,
            scroll: ScrollViewState::new(ScrollAxes::Vertical),
        }
    }

    #[must_use]
    pub fn with_options(mut self, options: ListViewOptions) -> Self {
        self.options = options;
        self
    }

    #[must_use]
    pub const fn with_row_count(mut self, row_count: usize) -> Self {
        self.row_count = row_count;
        self
    }

    #[must_use]
    pub fn with_selection(mut self, selection: Selection<usize>) -> Self {
        self.selection = selection;
        self
    }

    #[must_use]
    pub fn with_selection_mode(mut self, mode: SelectionMode) -> Self {
        self.selection.set_mode(mode);
        self
    }

    #[must_use]
    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.options.description = Some(description.into());
        self
    }

    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.options.is_disabled = disabled;
        self
    }

    #[must_use]
    pub fn row_height(scale: Scale) -> f32 {
        resolve_length_or(
            token_by_name("list-view-minimum-height"),
            Theme::Light,
            scale,
            40.0,
        )
    }

    #[must_use]
    pub fn min_width(scale: Scale) -> f32 {
        resolve_length_or(
            token_by_name("list-view-minimum-width"),
            Theme::Light,
            scale,
            200.0,
        )
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::List
    }

    /// 全行数を `size_of_set` に持つ容器の node。範囲外の行はツリーに含まれないため、行側は `item_node` が位置を出力する。
    #[must_use]
    pub fn accesskit_node(&self) -> Node {
        let mut node = Node::new(Role::List);
        node.set_size_of_set(self.row_count);
        node
    }

    /// 行 `index` の node。`position_in_set` は 0 起点。
    #[must_use]
    pub fn item_node(&self, index: usize) -> Node {
        let mut node = Node::new(Role::ListItem);
        node.set_position_in_set(index);
        node.set_size_of_set(self.row_count);
        if self.selection.mode() != SelectionMode::None {
            node.set_selected(self.selection.contains(&index));
        }
        node
    }

    /// `focused` の行を窓へ入れる。窓の寸法は直前の `Measured` による。
    pub fn reveal_focused(&mut self, scale: Scale) {
        if let Some(index) = self.focused {
            let rect = row_rect(index, Self::row_height(scale), self.scroll.viewport[0]);
            let _ = ScrollView.reduce(&mut self.scroll, ScrollViewAction::ScrollIntoView { rect });
        }
    }

    /// 大きさ `size` の窓へ `visible_range` の行だけを置く。`label` は行の文字、`tag` は部位ごとの `View::target`。
    #[must_use]
    pub fn view_with(
        &self,
        theme: Theme,
        scale: Scale,
        size: [f32; 2],
        label: impl Fn(usize) -> String,
        tag: impl Fn(ListViewPart) -> u32,
    ) -> View {
        let font = view::font(Size::M, scale);
        let color = view::content_color(theme, scale, false);
        self.view_rows(
            theme,
            scale,
            size,
            |index| View::text(label(index), font, 400.0, color),
            tag,
        )
    }

    /// `view_with` の行の中身を `content` で組む版。
    #[must_use]
    pub fn view_rows(
        &self,
        theme: Theme,
        scale: Scale,
        size: [f32; 2],
        content: impl Fn(usize) -> View,
        tag: impl Fn(ListViewPart) -> u32,
    ) -> View {
        let width = size[0].max(Self::min_width(scale));
        let height = size[1];
        let row_height = Self::row_height(scale);
        let range = visible_range(
            self.scroll.offset[1],
            height,
            row_height,
            self.row_count,
            OVERSCAN,
        );
        let (top, bottom) = spacer_heights(&range, row_height, self.row_count);
        let selected_fill = view::gray(100, theme, scale);
        let focus_color = view::token_color("focus-indicator-color", theme, scale);
        let radius = resolve_length_or(
            token_by_name("list-view-item-top-corner-radius"),
            Theme::Light,
            scale,
            8.0,
        );
        let end_edge = resolve_length_or(
            token_by_name("list-view-end-edge-to-content"),
            Theme::Light,
            scale,
            6.0,
        );
        let rows = range.map(|index| {
            let row = View::row()
                .size(width, row_height)
                .pad(12.0, 0.0, end_edge, 0.0)
                .align_center()
                .radius(radius)
                .fill(if self.selection.contains(&index) {
                    selected_fill
                } else {
                    view::CLEAR
                })
                .target(tag(ListViewPart::Row(index)))
                .with(content(index));
            if self.focused == Some(index) {
                row.border(2.0, focus_color)
            } else {
                row
            }
        });
        let content = View::column()
            .with(View::boxed().size(width, top))
            .with_all(rows)
            .with(View::boxed().size(width, bottom));
        self.scroll
            .view_with(theme, scale, [width, height], content, |part| {
                tag(ListViewPart::Scroll(part))
            })
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ListViewAction {
    /// 行の押下。`Selection` の規則 (Shift で範囲、それ以外で反転) に従い、`focused` を行へ移す。
    Click {
        index: usize,
        modifiers: Modifiers,
    },
    Focus(FocusMove),
    /// `focused` の行の選択を反転する (Enter / Space)。
    Activate,
    SelectAll,
    Clear,
    /// 行数の変更。範囲外になった `focused` と選択を除く。
    SetRowCount(usize),
    Scroll(ScrollViewAction),
}

#[derive(Debug, Default, Clone, Copy)]
pub struct ListView;

impl Reducer for ListView {
    type State = ListViewState;
    type Action = ListViewAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            ListViewAction::Click { index, modifiers } if index < state.row_count => {
                state.focused = Some(index);
                state.selection.apply_contiguous(
                    SelectionAction::Click {
                        key: index,
                        modifiers,
                    },
                    state.row_count,
                );
            }
            ListViewAction::Click { .. } => {}
            ListViewAction::Focus(step) => {
                state.focused = moved_focus(state.focused, state.row_count, step);
            }
            ListViewAction::Activate => {
                if let Some(index) = state.focused {
                    state
                        .selection
                        .apply_contiguous(SelectionAction::Toggle(index), state.row_count);
                }
            }
            ListViewAction::SelectAll => {
                state
                    .selection
                    .apply_contiguous(SelectionAction::SelectAll, state.row_count);
            }
            ListViewAction::Clear => {
                state
                    .selection
                    .apply_contiguous(SelectionAction::Clear, state.row_count);
            }
            ListViewAction::SetRowCount(count) => {
                state.row_count = count;
                state.focused = state.focused.filter(|&index| index < count);
                state.selection.retain(|&index| index < count);
            }
            ListViewAction::Scroll(action) => {
                let _ = ScrollView.reduce(&mut state.scroll, action);
            }
        }
        Effect::none()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CTRL: Modifiers = Modifiers {
        shift: false,
        ctrl: true,
        alt: false,
        logo: false,
    };

    fn run(mode: SelectionMode, actions: &[ListViewAction]) -> ListViewState {
        let mut state = ListViewState::new(5, mode);
        for &action in actions {
            let _ = ListView.reduce(&mut state, action);
        }
        state
    }

    fn click(index: usize) -> ListViewAction {
        ListViewAction::Click {
            index,
            modifiers: Modifiers::default(),
        }
    }

    fn shift_click(index: usize) -> ListViewAction {
        ListViewAction::Click {
            index,
            modifiers: Modifiers {
                shift: true,
                ..Modifiers::default()
            },
        }
    }

    fn selected(state: &ListViewState) -> Vec<usize> {
        state.selection.selected().iter().copied().collect()
    }

    #[test]
    fn click_on_huge_virtual_list_does_not_materialize_order() {
        // 全行 Vec を作る実装では 8 GB 確保になる件数。クリック自体は O(1) で済む。
        let mut state = ListViewState::new(1_000_000_000, SelectionMode::Multiple);
        let _ = ListView.reduce(&mut state, click(42));
        assert_eq!(selected(&state), [42]);
        let _ = ListView.reduce(&mut state, shift_click(44));
        assert_eq!(selected(&state), [42, 43, 44]);
    }

    /// (名前, モード, Action 列, 選択, `focused`)。
    type Case = (
        &'static str,
        SelectionMode,
        Vec<ListViewAction>,
        Vec<usize>,
        Option<usize>,
    );

    #[test]
    fn reducer_table() {
        use FocusMove::{Down, End, Home, Up};
        let cases: [Case; 10] = [
            (
                "単一選択は置換",
                SelectionMode::Single,
                vec![click(1), click(3)],
                vec![3],
                Some(3),
            ),
            (
                "複数選択は反転",
                SelectionMode::Multiple,
                vec![click(1), click(3), click(1)],
                vec![3],
                Some(1),
            ),
            (
                "Shift は範囲",
                SelectionMode::Multiple,
                vec![click(1), shift_click(3)],
                vec![1, 2, 3],
                Some(3),
            ),
            (
                "Ctrl は反転",
                SelectionMode::Multiple,
                vec![
                    click(0),
                    ListViewAction::Click {
                        index: 2,
                        modifiers: CTRL,
                    },
                ],
                vec![0, 2],
                Some(2),
            ),
            (
                "選択なしは選択しない",
                SelectionMode::None,
                vec![click(1)],
                vec![],
                Some(1),
            ),
            (
                "範囲外の押下は無視",
                SelectionMode::Single,
                vec![click(5)],
                vec![],
                None,
            ),
            (
                "矢印は端で止まる",
                SelectionMode::Single,
                vec![
                    ListViewAction::Focus(Down),
                    ListViewAction::Focus(Up),
                    ListViewAction::Focus(Up),
                ],
                vec![],
                Some(0),
            ),
            (
                "Home と End",
                SelectionMode::Single,
                vec![ListViewAction::Focus(End), ListViewAction::Focus(Down)],
                vec![],
                Some(4),
            ),
            (
                "Activate は focused を選ぶ",
                SelectionMode::Single,
                vec![
                    ListViewAction::Focus(Home),
                    ListViewAction::Focus(Down),
                    ListViewAction::Activate,
                ],
                vec![1],
                Some(1),
            ),
            (
                "全選択と解除",
                SelectionMode::Multiple,
                vec![
                    ListViewAction::SelectAll,
                    ListViewAction::Clear,
                    ListViewAction::SelectAll,
                ],
                vec![0, 1, 2, 3, 4],
                None,
            ),
        ];
        for (name, mode, actions, expected, focused) in cases {
            let state = run(mode, &actions);
            assert_eq!(selected(&state), expected, "{name}");
            assert_eq!(state.focused, focused, "{name}");
        }
    }

    #[test]
    fn shrinking_rows_drops_focus_and_selection() {
        let state = run(
            SelectionMode::Multiple,
            &[click(1), click(4), ListViewAction::SetRowCount(3)],
        );
        assert_eq!(state.row_count, 3);
        assert_eq!(selected(&state), [1]);
        assert_eq!(state.focused, None);
    }

    #[test]
    fn empty_list_has_no_focus() {
        let mut state = ListViewState::new(0, SelectionMode::Single);
        let _ = ListView.reduce(&mut state, ListViewAction::Focus(FocusMove::Down));
        assert_eq!(state.focused, None);
    }

    #[test]
    fn accessibility_reports_position_and_size() {
        let state = run(SelectionMode::Single, &[click(2)]);
        assert_eq!(state.accesskit_node().size_of_set(), Some(5));
        let item = state.item_node(2);
        assert_eq!(item.role(), Role::ListItem);
        assert_eq!(item.position_in_set(), Some(2));
        assert_eq!(item.is_selected(), Some(true));
        assert_eq!(state.item_node(0).is_selected(), Some(false));
    }
}
