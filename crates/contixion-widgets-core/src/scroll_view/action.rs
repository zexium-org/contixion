use contixion_core::{Effect, Reducer};
use contixion_layout::{Layout, Tree};
use std::time::Duration;

use crate::host::Target;
use crate::scroll_bar::{ScrollAxis, pick};

use super::state::{ScrollDir, ScrollPart, ScrollViewState, ThumbGrab, finite, length};

/// `Step` の移動量。`contixion-platform` の `WHEEL_LINE_PX` と同じ値。
const LINE_STEP: f32 = 40.0;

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
    /// スムーズスクロールを経過時間だけ進める。
    Tick(Duration),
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
            ScrollViewAction::ScrollTo(offset) => state.jump_to(offset),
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
            ScrollViewAction::Tick(dt) => {
                state.tick(dt);
            }
        }
        state.settle();
        Effect::none()
    }
}
