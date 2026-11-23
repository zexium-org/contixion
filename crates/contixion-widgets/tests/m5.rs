//! M5: 仮想化。100,000 行でも生成するノードが表示行 + 2 × overscan に収まること。

use contixion_core::Reducer;
use contixion_layout::compute;
use contixion_widgets::tokens::{Scale, Theme};
use contixion_widgets::{
    Built, FocusMove, ListView, ListViewAction, ListViewPart, ListViewState, OVERSCAN, ScrollAxis,
    ScrollPart, ScrollViewAction, SelectionMode, Table, TableAction, TablePart, TableState,
    TextRun, TreeRowMeta, TreeView, TreeViewAction, TreeViewPart, TreeViewState, View,
    visible_range,
};

const ROWS: usize = 100_000;
const WINDOW: [f32; 2] = [300.0, 400.0];
const ROW_HEIGHT: f32 = 40.0;
const ROW_TAG: u32 = 1_000_000;
const DISCLOSURE_TAG: u32 = 2_000_000;
const VIEWPORT_TAG: u32 = 1;

fn measure(run: &TextRun) -> [f32; 2] {
    let width: f32 = run.text.chars().map(|_| run.size * 0.5).sum();
    [width, run.size * 1.3]
}

fn row_tag(index: usize) -> u32 {
    ROW_TAG + u32::try_from(index).unwrap_or_default()
}

const fn scroll_tag(part: ScrollPart) -> u32 {
    match part {
        ScrollPart::Viewport => VIEWPORT_TAG,
        _ => 2,
    }
}

/// 行の `tag` (`ROW_TAG..DISCLOSURE_TAG`) から行の添字を得る。
fn rows_in(built: &Built) -> Vec<usize> {
    built
        .targets
        .iter()
        .filter(|target| (ROW_TAG..DISCLOSURE_TAG).contains(&target.tag))
        .map(|target| usize::try_from(target.tag - ROW_TAG).unwrap_or_default())
        .collect()
}

/// 内容を `rows` 行・窓 `WINDOW` として `offset` までスクロールした状態の `Measured` と `ScrollTo`。
fn scrolled(rows: usize, offset: f32) -> [ScrollViewAction; 2] {
    [
        ScrollViewAction::Measured {
            viewport: WINDOW,
            content: [WINDOW[0], ROW_HEIGHT * count_f32(rows)],
        },
        ScrollViewAction::ScrollTo([0.0, offset]),
    ]
}

/// 行数は 2^24 以下。
#[expect(
    clippy::cast_precision_loss,
    reason = "行数は 2^24 以下で f32 が厳密に表せる"
)]
const fn count_f32(value: usize) -> f32 {
    value as f32
}

fn list(rows: usize, offset: f32) -> ListViewState {
    let mut state = ListViewState::new(rows, SelectionMode::Multiple);
    for action in scrolled(rows, offset) {
        let _ = ListView.reduce(&mut state, ListViewAction::Scroll(action));
    }
    state
}

fn list_view(state: &ListViewState) -> View {
    state.view_with(
        Theme::Light,
        Scale::Desktop,
        WINDOW,
        |index| format!("Row {index}"),
        |part| match part {
            ListViewPart::Row(index) => row_tag(index),
            ListViewPart::Scroll(part) => scroll_tag(part),
        },
    )
}

#[test]
fn list_view_generates_only_the_visible_rows() -> Result<(), &'static str> {
    for offset in [0.0, 2_000_000.0, 3_999_600.0] {
        let state = list(ROWS, offset);
        let built = list_view(&state).build(&measure).map_err(|_| "build")?;
        let range = visible_range(
            state.scroll.offset[1],
            WINDOW[1],
            ROW_HEIGHT,
            ROWS,
            OVERSCAN,
        );
        let mut rows = rows_in(&built);
        rows.sort_unstable();
        assert_eq!(rows, range.collect::<Vec<_>>(), "offset {offset}");
        let shown = 10;
        assert!(rows.len() <= shown + 2 * OVERSCAN + 1, "offset {offset}");
    }
    Ok(())
}

#[test]
fn list_view_node_count_does_not_depend_on_row_count() {
    let small = list_view(&list(1_000, 0.0)).node_count();
    let large = list_view(&list(ROWS, 0.0)).node_count();
    assert_eq!(small, large);
}

#[test]
fn list_view_window_covers_the_whole_viewport() -> Result<(), &'static str> {
    let state = list(ROWS, 1_234_567.0);
    let built = list_view(&state).build(&measure).map_err(|_| "build")?;
    let rows = rows_in(&built);
    let first = rows.iter().min().copied().ok_or("rows")?;
    let last = rows.iter().max().copied().ok_or("rows")?;
    let top = state.scroll.offset[1];
    assert!(count_f32(first) * ROW_HEIGHT <= top);
    assert!(count_f32(last + 1) * ROW_HEIGHT >= top + WINDOW[1]);
    Ok(())
}

#[test]
fn table_pins_the_header_and_generates_only_the_visible_rows() -> Result<(), &'static str> {
    let mut state = TableState::new(ROWS);
    let pitch = state.row_pitch(Scale::Desktop);
    let measured = ScrollViewAction::Measured {
        viewport: WINDOW,
        content: [WINDOW[0], pitch * count_f32(ROWS)],
    };
    let jump = ScrollViewAction::ScrollTo([0.0, 1_000_000.0]);
    for action in [measured, jump] {
        let _ = Table.reduce(&mut state, TableAction::Scroll(action));
    }
    let header = ["Name".to_string(), "Type".to_string()];
    let view = state.view_with(
        Theme::Light,
        Scale::Desktop,
        WINDOW[1],
        &header,
        &[],
        |part| match part {
            TablePart::Row(index) => row_tag(index),
            TablePart::Scroll(part) => scroll_tag(part),
        },
    );
    let built = view.build(&measure).map_err(|_| "build")?;
    let range = visible_range(
        state.scroll.offset[1],
        WINDOW[1] - pitch,
        pitch,
        ROWS,
        OVERSCAN,
    );
    let mut rows = rows_in(&built);
    rows.sort_unstable();
    assert_eq!(rows, range.collect::<Vec<_>>());

    let layout = compute(&built.tree, [400.0, 500.0]);
    let viewport = built
        .targets
        .iter()
        .find(|target| target.tag == VIEWPORT_TAG)
        .ok_or("viewport")?;
    let rect = layout
        .rects
        .get(built.tree.index(viewport.node))
        .ok_or("rect")?;
    assert!((rect.y - pitch).abs() < 1e-3, "窓の上端は固定ヘッダの直下");
    Ok(())
}

/// 深さ `i % 4` の平坦な `ROWS` 行。
fn tree_rows() -> Vec<TreeRowMeta> {
    (0..ROWS)
        .map(|index| TreeRowMeta {
            id: u64::try_from(index).unwrap_or_default(),
            depth: index % 4,
            expandable: index.is_multiple_of(3),
        })
        .collect()
}

fn tree_view(state: &TreeViewState) -> View {
    state.view_with(
        Theme::Light,
        Scale::Desktop,
        WINDOW,
        |id| format!("Node {id}"),
        |part| match part {
            TreeViewPart::Row(id) => ROW_TAG + u32::try_from(id).unwrap_or_default(),
            TreeViewPart::Disclosure(id) => DISCLOSURE_TAG + u32::try_from(id).unwrap_or_default(),
            TreeViewPart::Scroll(part) => scroll_tag(part),
        },
    )
}

#[test]
fn tree_view_generates_only_the_visible_rows() -> Result<(), &'static str> {
    let mut state = TreeViewState::new(SelectionMode::Single);
    let _ = TreeView.reduce(&mut state, TreeViewAction::SetRows(tree_rows()));
    for action in scrolled(ROWS, 2_000_000.0) {
        let _ = TreeView.reduce(&mut state, TreeViewAction::Scroll(action));
    }
    let built = tree_view(&state).build(&measure).map_err(|_| "build")?;
    let range = visible_range(
        state.scroll.offset[1],
        WINDOW[1],
        ROW_HEIGHT,
        ROWS,
        OVERSCAN,
    );
    let mut rows = rows_in(&built);
    rows.sort_unstable();
    assert_eq!(rows, range.collect::<Vec<_>>());
    Ok(())
}

#[test]
fn tree_view_keeps_the_focused_row_in_the_window() {
    let mut state = TreeViewState::new(SelectionMode::Single);
    let _ = TreeView.reduce(&mut state, TreeViewAction::SetRows(tree_rows()));
    for action in scrolled(ROWS, 0.0) {
        let _ = TreeView.reduce(&mut state, TreeViewAction::Scroll(action));
    }
    let _ = TreeView.reduce(&mut state, TreeViewAction::Focus(FocusMove::End));
    state.reveal_focused(Scale::Desktop);
    let max = state.scroll.max_offset(ScrollAxis::Vertical);
    assert!((state.scroll.offset[1] - max).abs() < 1e-3);
}
