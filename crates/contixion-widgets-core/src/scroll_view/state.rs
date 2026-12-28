use crate::scroll_bar::{
    AXES, ScrollAxis, ScrollBarState, THICKNESS, THICKNESS_HOVER, offset_at, pick, put,
    scroll_range,
};
use crate::tokens::{Scale, Theme};
use crate::view::View;
use accesskit::{Node, Role};

/// スクロールできる軸。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ScrollAxes {
    #[default]
    Vertical,
    Horizontal,
    Both,
}

impl ScrollAxes {
    pub(super) const fn enables(self, axis: ScrollAxis) -> bool {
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
    pub(super) const fn sign(self) -> f32 {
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
pub(super) struct ThumbGrab {
    pub(super) axis: ScrollAxis,
    pub(super) grab: f32,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct ScrollViewState {
    pub axes: ScrollAxes,
    pub offset: [f32; 2],
    pub viewport: [f32; 2],
    pub content: [f32; 2],
    pub hovered: bool,
    pub(super) drag: Option<ThumbGrab>,
}

/// 長さ。非数・無限大・負値は 0。
pub(super) const fn length(value: f32) -> f32 {
    if value.is_finite() {
        value.max(0.0)
    } else {
        0.0
    }
}

/// 有限値。非数・無限大は 0。
pub(super) const fn finite(value: f32) -> f32 {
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
    pub(super) fn settle(&mut self) {
        for axis in AXES {
            let next = finite(pick(axis, self.offset)).clamp(0.0, self.max_offset(axis));
            put(&mut self.offset, axis, next);
        }
    }

    /// 有効な軸の `offset` を `delta` だけ動かす。
    pub(super) fn scroll_by(&mut self, axis: ScrollAxis, delta: f32) {
        if self.axes.enables(axis) {
            let next = pick(axis, self.offset) + finite(delta);
            put(&mut self.offset, axis, next);
        }
    }

    /// 内容座標の矩形 [x0, y0, x1, y1] を窓へ入れる。窓より大きい矩形は先頭を合わせる。
    pub(super) fn reveal(&mut self, [x0, y0, x1, y1]: [f32; 4]) {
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
    pub(super) fn drag_thumb(&mut self, axis: ScrollAxis, pos: f32) {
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
