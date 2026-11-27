//! `ScrollView` ウィジェット。固定の大きさの窓 (`Clip`) の中で内容を動かす。
//!
//! 単位は論理 px。`offset` は内容の原点から窓の左上までの距離で、内容は窓の中で `-offset` だけ動く。
//!
//! 不変条件: 有効な軸 a で `0 ≤ offset[a] ≤ max(content[a] − viewport[a], 0)`。無効な軸で `offset[a] = 0`。
//! 状態を変える Reducer の全ての分岐の後に `ScrollViewState::settle` が `offset` を範囲へ収める。
//! 範囲は `max(…, 0)` により非負かつ非数でないため、`clamp` は panic せず、不変条件は全ての Action の後で成立する。
//!
//! 測定: `content` と `viewport` はホストがレイアウト後に `ScrollViewAction::measured` で求めて送る。
//! `content` は内容ノードの自然寸法であり、`offset` に依存しない。`offset` が変わった場合の再レイアウトは 1 回で足りる。

use crate::tokens::{Scale, Theme};
use accesskit::{Node, Role};
use contixion_core::{Effect, Reducer};
use contixion_layout::{Layout, Tree};

use crate::host::Target;
use crate::scroll_bar::{
    AXES, ScrollAxis, ScrollBarState, THICKNESS, THICKNESS_HOVER, offset_at, pick, put,
    scroll_range,
};
use crate::view::View;

/// `Step` の移動量。`contixion-platform` の `WHEEL_LINE_PX` と同じ値。
const LINE_STEP: f32 = 40.0;

/// スクロールできる軸。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ScrollAxes {
    #[default]
    Vertical,
    Horizontal,
    Both,
}

impl ScrollAxes {
    const fn enables(self, axis: ScrollAxis) -> bool {
        matches!(
            (self, axis),
            (Self::Both, _)
                | (Self::Vertical, ScrollAxis::Vertical)
                | (Self::Horizontal, ScrollAxis::Horizontal)
        )
    }
}

/// 軸に沿った向き。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScrollDir {
    /// 先頭 (左・上) へ。
    Backward,
    /// 末尾 (右・下) へ。
    Forward,
}

impl ScrollDir {
    const fn sign(self) -> f32 {
        match self {
            Self::Backward => -1.0,
            Self::Forward => 1.0,
        }
    }
}

/// `view_with` が `View::target` に付ける部位。`tag` の値はホストが決める。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScrollPart {
    /// 内容を切り取る窓。
    Viewport,
    /// 窓の中の内容。
    Content,
    Track(ScrollAxis),
    Thumb(ScrollAxis),
}

/// つまみを押した位置。`grab` はつまみの先頭から押した位置までの距離。
#[derive(Debug, Clone, Copy, PartialEq)]
struct ThumbGrab {
    axis: ScrollAxis,
    grab: f32,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct ScrollViewState {
    pub axes: ScrollAxes,
    pub offset: [f32; 2],
    pub viewport: [f32; 2],
    pub content: [f32; 2],
    pub hovered: bool,
    drag: Option<ThumbGrab>,
}

/// 長さ。非数・無限大・負値は 0。
const fn length(value: f32) -> f32 {
    if value.is_finite() {
        value.max(0.0)
    } else {
        0.0
    }
}

/// 有限値。非数・無限大は 0。
const fn finite(value: f32) -> f32 {
    if value.is_finite() { value } else { 0.0 }
}

impl ScrollViewState {
    #[must_use]
    pub fn new(axes: ScrollAxes) -> Self {
        Self {
            axes,
            ..Self::default()
        }
    }

    #[must_use]
    pub const fn is_dragging(&self) -> bool {
        self.drag.is_some()
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::ScrollView
    }

    /// 軸の最大オフセット。無効な軸は 0。
    #[must_use]
    pub const fn max_offset(&self, axis: ScrollAxis) -> f32 {
        if self.axes.enables(axis) {
            scroll_range(pick(axis, self.viewport), pick(axis, self.content))
        } else {
            0.0
        }
    }

    /// 軸のバーを表示する。軸が有効で、内容が窓より大きい。
    #[must_use]
    pub const fn shows_bar(&self, axis: ScrollAxis) -> bool {
        self.axes.enables(axis) && pick(axis, self.content) > pick(axis, self.viewport)
    }

    /// 軸のトラックの長さ。反対の軸のバーも表示するときは、角の分を除く。
    const fn track(&self, axis: ScrollAxis) -> f32 {
        let corner = if self.shows_bar(axis.other()) {
            THICKNESS_HOVER
        } else {
            0.0
        };
        (pick(axis, self.viewport) - corner).max(0.0)
    }

    /// `offset` を各軸の有効範囲へ収める。
    fn settle(&mut self) {
        for axis in AXES {
            let next = finite(pick(axis, self.offset)).clamp(0.0, self.max_offset(axis));
            put(&mut self.offset, axis, next);
        }
    }

    /// 有効な軸の `offset` を `delta` だけ動かす。
    fn scroll_by(&mut self, axis: ScrollAxis, delta: f32) {
        if self.axes.enables(axis) {
            let next = pick(axis, self.offset) + finite(delta);
            put(&mut self.offset, axis, next);
        }
    }

    /// 内容座標の矩形 [x0, y0, x1, y1] を窓へ入れる。窓より大きい矩形は先頭を合わせる。
    fn reveal(&mut self, [x0, y0, x1, y1]: [f32; 4]) {
        for (axis, (first, last)) in [
            (ScrollAxis::Horizontal, (x0, x1)),
            (ScrollAxis::Vertical, (y0, y1)),
        ] {
            if !self.axes.enables(axis) {
                continue;
            }
            let (low, high) = (finite(first.min(last)), finite(first.max(last)));
            let (offset, viewport) = (pick(axis, self.offset), pick(axis, self.viewport));
            let next = if low < offset {
                low
            } else if high > offset + viewport {
                (high - viewport).min(low)
            } else {
                offset
            };
            put(&mut self.offset, axis, next);
        }
    }

    /// つまみの先頭がトラック先頭から `pos − grab` にあるときの `offset` へ動かす。
    fn drag_thumb(&mut self, axis: ScrollAxis, pos: f32) {
        let Some(held) = self.drag.filter(|held| held.axis == axis) else {
            return;
        };
        let next = offset_at(
            self.track(axis),
            pick(axis, self.viewport),
            pick(axis, self.content),
            finite(pos) - held.grab,
        );
        put(&mut self.offset, axis, next);
    }

    #[must_use]
    pub fn accesskit_node(&self) -> Node {
        let mut node = Node::new(Role::ScrollView);
        let value = |axis| f64::from(pick(axis, self.offset));
        let high = |axis| f64::from(self.max_offset(axis));
        if self.axes.enables(ScrollAxis::Horizontal) {
            node.set_scroll_x(value(ScrollAxis::Horizontal));
            node.set_scroll_x_min(0.0);
            node.set_scroll_x_max(high(ScrollAxis::Horizontal));
        }
        if self.axes.enables(ScrollAxis::Vertical) {
            node.set_scroll_y(value(ScrollAxis::Vertical));
            node.set_scroll_y_min(0.0);
            node.set_scroll_y_max(high(ScrollAxis::Vertical));
        }
        node
    }

    /// 大きさ `size` の窓に `content` を入れる。バーは窓の右端・下端に重ねる。
    ///
    /// 部位ごとの `View::target` は `tag` が返す値。`ScrollViewAction::measured` が同じ `tag` で
    /// `Viewport` と `Content` を探す。
    #[must_use]
    pub fn view_with(
        &self,
        theme: Theme,
        scale: Scale,
        size: [f32; 2],
        content: View,
        tag: impl Fn(ScrollPart) -> u32,
    ) -> View {
        let [width, height] = size;
        let window = View::clip()
            .size(width, height)
            .scroll(self.offset[0], self.offset[1])
            .target(tag(ScrollPart::Viewport))
            .with(content.target(tag(ScrollPart::Content)));
        let thickness = if self.hovered {
            THICKNESS_HOVER
        } else {
            THICKNESS
        };
        let mut root = View::boxed().size(width, height).with(window);
        for axis in AXES.into_iter().filter(|&axis| self.shows_bar(axis)) {
            let bar = ScrollBarState {
                orientation: axis,
                offset: pick(axis, self.offset),
                viewport: pick(axis, self.viewport),
                content: pick(axis, self.content),
                hovered: self.hovered,
            }
            .view(
                theme,
                scale,
                self.track(axis),
                [
                    Some(tag(ScrollPart::Track(axis))),
                    Some(tag(ScrollPart::Thumb(axis))),
                ],
            );
            root = root.with(match axis {
                ScrollAxis::Vertical => bar.at(width - thickness, 0.0),
                ScrollAxis::Horizontal => bar.at(0.0, height - thickness),
            });
        }
        root
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ScrollViewAction {
    /// ホイールの移動量。符号は `Input::Wheel` と同じで、正の値は内容を右・下へ動かす。
    Wheel {
        dx: f32,
        dy: f32,
    },
    /// レイアウト後の窓と内容の寸法。
    Measured {
        viewport: [f32; 2],
        content: [f32; 2],
    },
    ScrollTo([f32; 2]),
    /// 内容座標の矩形 [x0, y0, x1, y1] を窓へ入れる。
    ScrollIntoView {
        rect: [f32; 4],
    },
    Step {
        axis: ScrollAxis,
        dir: ScrollDir,
    },
    Page {
        axis: ScrollAxis,
        dir: ScrollDir,
    },
    ThumbPress {
        axis: ScrollAxis,
        grab: f32,
    },
    /// `pos` はトラック先頭からポインタまでの距離。
    ThumbDrag {
        axis: ScrollAxis,
        pos: f32,
    },
    ThumbRelease,
    SetHovered(bool),
}

impl ScrollViewAction {
    /// 直前のレイアウトから `Measured` を作る。`Viewport` と `Content` のどちらかが `targets` にない場合は `None`。
    ///
    /// `layout` の矩形は物理 px であり、`scale_factor` で割って論理 px にする。
    #[must_use]
    pub fn measured(
        tree: &Tree,
        layout: &Layout,
        targets: &[Target],
        tag: impl Fn(ScrollPart) -> u32,
        scale_factor: f32,
    ) -> Option<Self> {
        let size = |part: ScrollPart| {
            let wanted = tag(part);
            let target = targets.iter().find(|target| target.tag == wanted)?;
            let rect = layout.rects.get(tree.index(target.node))?;
            Some([rect.width / scale_factor, rect.height / scale_factor])
        };
        Some(Self::Measured {
            viewport: size(ScrollPart::Viewport)?,
            content: size(ScrollPart::Content)?,
        })
    }
}

#[derive(Debug, Default, Clone, Copy)]
pub struct ScrollView;

crate::impl_interactive!(ScrollViewState, ScrollView, ScrollViewAction {
    set_hovered => SetHovered,
});

impl Reducer for ScrollView {
    type State = ScrollViewState;
    type Action = ScrollViewAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            ScrollViewAction::Wheel { dx, dy } => {
                state.scroll_by(ScrollAxis::Horizontal, -dx);
                state.scroll_by(ScrollAxis::Vertical, -dy);
            }
            ScrollViewAction::Measured { viewport, content } => {
                state.viewport = viewport.map(length);
                state.content = content.map(length);
            }
            ScrollViewAction::ScrollTo(offset) => state.offset = offset.map(finite),
            ScrollViewAction::ScrollIntoView { rect } => state.reveal(rect),
            ScrollViewAction::Step { axis, dir } => state.scroll_by(axis, dir.sign() * LINE_STEP),
            ScrollViewAction::Page { axis, dir } => {
                state.scroll_by(axis, dir.sign() * pick(axis, state.viewport));
            }
            ScrollViewAction::ThumbPress { axis, grab } => {
                state.drag = state.axes.enables(axis).then_some(ThumbGrab {
                    axis,
                    grab: finite(grab),
                });
            }
            ScrollViewAction::ThumbDrag { axis, pos } => state.drag_thumb(axis, pos),
            ScrollViewAction::ThumbRelease => state.drag = None,
            ScrollViewAction::SetHovered(hovered) => state.hovered = hovered,
        }
        state.settle();
        Effect::none()
    }
}

#[cfg(test)]
mod tests {
    use contixion_layout::{TreeError, compute};

    use super::*;
    use crate::host::hit_test;
    use crate::view::TextRun;

    const X: ScrollAxis = ScrollAxis::Horizontal;
    const Y: ScrollAxis = ScrollAxis::Vertical;
    const BIG: [f32; 2] = [400.0, 400.0];
    const WINDOW: [f32; 2] = [100.0, 100.0];

    /// (名前, 有効な軸, 内容の寸法, Action 列, 期待する `offset`)。
    type Case = (
        &'static str,
        ScrollAxes,
        [f32; 2],
        Vec<ScrollViewAction>,
        [f32; 2],
    );

    fn close(left: f32, right: f32) -> bool {
        (left - right).abs() < 1e-4
    }

    fn run(axes: ScrollAxes, content: [f32; 2], actions: &[ScrollViewAction]) -> ScrollViewState {
        let mut state = ScrollViewState::new(axes);
        let mut reducer = ScrollView;
        let measured = ScrollViewAction::Measured {
            viewport: WINDOW,
            content,
        };
        for &action in std::iter::once(&measured).chain(actions) {
            let _ = reducer.reduce(&mut state, action);
        }
        state
    }

    fn wheel(dx: f32, dy: f32) -> ScrollViewAction {
        ScrollViewAction::Wheel { dx, dy }
    }

    fn reveal(rect: [f32; 4]) -> ScrollViewAction {
        ScrollViewAction::ScrollIntoView { rect }
    }

    fn page(axis: ScrollAxis, dir: ScrollDir) -> ScrollViewAction {
        ScrollViewAction::Page { axis, dir }
    }

    fn at_100() -> ScrollViewAction {
        ScrollViewAction::ScrollTo([100.0, 100.0])
    }

    fn bound_cases() -> Vec<Case> {
        use ScrollAxes::{Both, Horizontal, Vertical};
        vec![
            (
                "wheel down",
                Both,
                BIG,
                vec![wheel(0.0, -50.0)],
                [0.0, 50.0],
            ),
            (
                "wheel right",
                Both,
                BIG,
                vec![wheel(-30.0, 0.0)],
                [30.0, 0.0],
            ),
            (
                "lower bound",
                Both,
                BIG,
                vec![wheel(20.0, 20.0)],
                [0.0, 0.0],
            ),
            (
                "upper bound",
                Both,
                BIG,
                vec![ScrollViewAction::ScrollTo([1000.0, 1000.0])],
                [300.0, 300.0],
            ),
            (
                "vertical ignores dx",
                Vertical,
                BIG,
                vec![wheel(-30.0, -10.0)],
                [0.0, 10.0],
            ),
            (
                "horizontal ignores dy",
                Horizontal,
                BIG,
                vec![wheel(-30.0, -10.0)],
                [30.0, 0.0],
            ),
            (
                "content smaller than viewport",
                Vertical,
                [100.0, 50.0],
                vec![ScrollViewAction::ScrollTo([10.0, 10.0])],
                [0.0, 0.0],
            ),
            (
                "measured reclamps",
                Vertical,
                BIG,
                vec![
                    ScrollViewAction::ScrollTo([0.0, 300.0]),
                    ScrollViewAction::Measured {
                        viewport: WINDOW,
                        content: [400.0, 200.0],
                    },
                ],
                [0.0, 100.0],
            ),
        ]
    }

    fn into_view_cases() -> Vec<Case> {
        use ScrollAxes::Both;
        vec![
            (
                "into view: left",
                Both,
                BIG,
                vec![at_100(), reveal([10.0, 120.0, 50.0, 140.0])],
                [10.0, 100.0],
            ),
            (
                "into view: right",
                Both,
                BIG,
                vec![at_100(), reveal([250.0, 120.0, 300.0, 140.0])],
                [200.0, 100.0],
            ),
            (
                "into view: up",
                Both,
                BIG,
                vec![at_100(), reveal([120.0, 10.0, 140.0, 50.0])],
                [100.0, 10.0],
            ),
            (
                "into view: down",
                Both,
                BIG,
                vec![at_100(), reveal([120.0, 250.0, 140.0, 300.0])],
                [100.0, 200.0],
            ),
            (
                "into view: already inside",
                Both,
                BIG,
                vec![at_100(), reveal([120.0, 120.0, 140.0, 140.0])],
                [100.0, 100.0],
            ),
            (
                "into view: larger than viewport aligns the start",
                Both,
                BIG,
                vec![at_100(), reveal([20.0, 20.0, 320.0, 320.0])],
                [20.0, 20.0],
            ),
        ]
    }

    fn move_cases() -> Vec<Case> {
        use ScrollAxes::Both;
        use ScrollDir::{Backward, Forward};
        vec![
            (
                "step",
                Both,
                BIG,
                vec![
                    ScrollViewAction::Step {
                        axis: Y,
                        dir: Forward,
                    },
                    ScrollViewAction::Step {
                        axis: X,
                        dir: Backward,
                    },
                ],
                [0.0, 40.0],
            ),
            (
                "page",
                Both,
                BIG,
                vec![
                    page(Y, Forward),
                    page(Y, Forward),
                    page(Y, Backward),
                    page(X, Forward),
                ],
                [100.0, 100.0],
            ),
            (
                "non-finite wheel",
                Both,
                BIG,
                vec![wheel(f32::NAN, f32::INFINITY)],
                [0.0, 0.0],
            ),
        ]
    }

    fn check(cases: Vec<Case>) {
        for (name, axes, content, actions, expected) in cases {
            let state = run(axes, content, &actions);
            assert!(
                close(state.offset[0], expected[0]) && close(state.offset[1], expected[1]),
                "{name}: {:?} != {expected:?}",
                state.offset
            );
        }
    }

    #[test]
    fn bounds_and_axes() {
        check(bound_cases());
    }

    #[test]
    fn into_view() {
        check(into_view_cases());
    }

    #[test]
    fn step_page_and_non_finite() {
        check(move_cases());
    }

    #[test]
    fn thumb_drag_maps_pointer_to_offset() {
        let press = |axis, grab| ScrollViewAction::ThumbPress { axis, grab };
        let drag = |axis, pos| ScrollViewAction::ThumbDrag { axis, pos };
        let cases = [
            (vec![press(Y, 5.0), drag(Y, 80.0)], 300.0),
            (vec![press(Y, 5.0), drag(Y, 45.0)], 160.0),
            (vec![press(Y, 5.0), drag(Y, -50.0)], 0.0),
            (vec![press(Y, 5.0), drag(X, 80.0)], 0.0),
            (vec![drag(Y, 80.0)], 0.0),
            (
                vec![
                    press(Y, 5.0),
                    drag(Y, 45.0),
                    ScrollViewAction::ThumbRelease,
                    drag(Y, 80.0),
                ],
                160.0,
            ),
        ];
        for (actions, expected) in cases {
            let state = run(ScrollAxes::Vertical, BIG, &actions);
            assert!(
                close(state.offset[1], expected),
                "{actions:?}: {}",
                state.offset[1]
            );
            assert!(close(state.offset[0], 0.0));
        }
    }

    #[test]
    fn thumb_press_requires_an_enabled_axis_and_release_clears_it() {
        let press = |axis| ScrollViewAction::ThumbPress { axis, grab: 0.0 };
        assert!(!run(ScrollAxes::Vertical, BIG, &[press(X)]).is_dragging());
        assert!(run(ScrollAxes::Vertical, BIG, &[press(Y)]).is_dragging());
        let released = [press(Y), ScrollViewAction::ThumbRelease];
        assert!(!run(ScrollAxes::Vertical, BIG, &released).is_dragging());
    }

    #[test]
    fn track_excludes_the_corner_when_both_bars_show() {
        let press = ScrollViewAction::ThumbPress { axis: Y, grab: 0.0 };
        let drag = ScrollViewAction::ThumbDrag { axis: Y, pos: 64.0 };
        let state = run(ScrollAxes::Both, BIG, &[press, drag]);
        assert!(close(state.offset[1], 300.0));
    }

    #[test]
    fn hover_is_recorded() {
        assert!(run(ScrollAxes::Both, BIG, &[ScrollViewAction::SetHovered(true)]).hovered);
    }

    fn tag(part: ScrollPart) -> u32 {
        match part {
            ScrollPart::Viewport => 0,
            ScrollPart::Content => 1,
            ScrollPart::Track(ScrollAxis::Vertical) => 2,
            ScrollPart::Thumb(ScrollAxis::Vertical) => 3,
            ScrollPart::Track(ScrollAxis::Horizontal) => 4,
            ScrollPart::Thumb(ScrollAxis::Horizontal) => 5,
        }
    }

    #[test]
    fn view_scrolls_content_and_reports_measured_sizes() -> Result<(), TreeError> {
        let measure = |_: &TextRun| [0.0, 0.0];
        let content = || View::boxed().size(80.0, 400.0).fill([1.0; 4]);
        let mut state = ScrollViewState::new(ScrollAxes::Vertical);
        let mut reducer = ScrollView;

        let first = state
            .view_with(Theme::Light, Scale::Desktop, WINDOW, content(), tag)
            .build(&measure)?;
        let laid = compute(&first.tree, WINDOW);
        let measured = ScrollViewAction::measured(&first.tree, &laid, &first.targets, tag, 1.0);
        assert_eq!(
            measured,
            Some(ScrollViewAction::Measured {
                viewport: WINDOW,
                content: [80.0, 400.0],
            })
        );
        for action in measured
            .into_iter()
            .chain([ScrollViewAction::ScrollTo([0.0, 50.0])])
        {
            let _ = reducer.reduce(&mut state, action);
        }

        let built = state
            .view_with(Theme::Light, Scale::Desktop, WINDOW, content(), tag)
            .build(&measure)?;
        let layout = compute(&built.tree, WINDOW);
        let rect = |part: ScrollPart| {
            let wanted = tag(part);
            built
                .targets
                .iter()
                .find(|target| target.tag == wanted)
                .and_then(|target| layout.rects.get(built.tree.index(target.node)))
                .map(|rect| (rect.y, rect.height))
        };
        assert_eq!(rect(ScrollPart::Viewport), Some((0.0, 100.0)));
        assert_eq!(rect(ScrollPart::Content), Some((-50.0, 400.0)));

        let hit = |point| hit_test(&built.tree, &layout, &built.targets, point).map(|t| t.tag);
        assert_eq!(hit([96.0, 20.0]), Some(3));
        assert_eq!(hit([96.0, 5.0]), Some(2));
        assert_eq!(hit([10.0, 10.0]), Some(1));
        Ok(())
    }

    #[test]
    fn bars_appear_only_for_overflowing_enabled_axes() {
        let count = |axes, content| {
            let state = run(axes, content, &[]);
            let view = state.view_with(Theme::Light, Scale::Desktop, WINDOW, View::empty(), tag);
            view.children.len()
        };
        assert_eq!(count(ScrollAxes::Vertical, [100.0, 400.0]), 2);
        assert_eq!(count(ScrollAxes::Vertical, [400.0, 100.0]), 1);
        assert_eq!(count(ScrollAxes::Both, [400.0, 400.0]), 3);
        assert_eq!(count(ScrollAxes::Both, [100.0, 100.0]), 1);
    }

    #[test]
    fn accessibility_reports_enabled_axes() {
        let mut state = run(ScrollAxes::Vertical, [400.0, 300.0], &[]);
        state.offset = [0.0, 20.0];
        let node = state.accesskit_node();
        assert_eq!(node.role(), Role::ScrollView);
        assert_eq!(node.scroll_x(), None);
        assert_eq!(node.scroll_y(), Some(20.0));
        assert_eq!(node.scroll_y_min(), Some(0.0));
        assert_eq!(node.scroll_y_max(), Some(200.0));
    }
}
