use crate::motion::MotionPreference;
use crate::scroll_bar::{
    AXES, ScrollAxis, ScrollBarState, THICKNESS, THICKNESS_HOVER, offset_at, pick, put,
    scroll_range,
};
use crate::tokens::{Scale, Theme};
use crate::view::View;
use accesskit::{Node, Role};
use std::time::Duration;

/// 滑走の時定数。この時間で残り距離が約 63% 縮む。
const TIME_CONSTANT: Duration = Duration::from_millis(80);
/// この距離未満は目標へ吸着する。
const SNAP_PX: f32 = 0.1;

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
    /// スムーズスクロールの目標。`Wheel` / `Step` / `Page` はここへ積み、`tick` が `offset` を寄せる。
    pub target_offset: [f32; 2],
    pub viewport: [f32; 2],
    pub content: [f32; 2],
    pub hovered: bool,
    pub(super) drag: Option<ThumbGrab>,
    pub(super) preference: MotionPreference,
    pub(super) gliding: bool,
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

    /// `offset` と `target_offset` を各軸の有効範囲へ収める。
    pub(super) fn settle(&mut self) {
        for axis in AXES {
            let max = self.max_offset(axis);
            let next = finite(pick(axis, self.offset)).clamp(0.0, max);
            put(&mut self.offset, axis, next);
            let target = finite(pick(axis, self.target_offset)).clamp(0.0, max);
            put(&mut self.target_offset, axis, target);
        }
        if self.offset == self.target_offset {
            self.gliding = false;
        }
    }

    /// モーション設定を与える。[`MotionPreference::Reduced`] では目標へ即時移動する。
    pub fn with_motion_preference(mut self, preference: MotionPreference) -> Self {
        self.set_motion_preference(preference);
        self
    }

    pub fn set_motion_preference(&mut self, preference: MotionPreference) {
        self.preference = preference;
        if preference.is_reduced() {
            self.offset = self.target_offset;
            self.gliding = false;
        }
    }

    #[must_use]
    pub const fn motion_preference(&self) -> MotionPreference {
        self.preference
    }

    /// 目標へ滑走中か。
    #[must_use]
    pub fn animating(&self) -> bool {
        self.gliding && self.offset != self.target_offset
    }

    /// 現在の滑走速度 (px/s)。目標との差に比例し、近づくほど減衰する。
    #[must_use]
    pub fn velocity(&self) -> [f32; 2] {
        if self.animating() {
            [
                (self.target_offset[0] - self.offset[0]) / TIME_CONSTANT.as_secs_f32(),
                (self.target_offset[1] - self.offset[1]) / TIME_CONSTANT.as_secs_f32(),
            ]
        } else {
            [0.0; 2]
        }
    }

    /// 経過時間だけ目標へ指数減衰で近づく。滑走が続く間は真。
    pub fn tick(&mut self, dt: Duration) -> bool {
        if !self.animating() {
            self.target_offset = self.offset;
            return false;
        }
        if self.preference.is_reduced() || self.drag.is_some() {
            self.offset = self.target_offset;
            self.gliding = false;
            return false;
        }
        let factor = 1.0 - (-dt.as_secs_f32() / TIME_CONSTANT.as_secs_f32()).exp();
        for axis in AXES {
            let current = pick(axis, self.offset);
            let target = pick(axis, self.target_offset);
            let next = if (target - current).abs() < SNAP_PX {
                target
            } else {
                current + (target - current) * factor
            };
            put(&mut self.offset, axis, next);
        }
        self.settle();
        self.animating()
    }

    /// 即時移動し、目標も合わせる。
    pub(super) fn jump_to(&mut self, offset: [f32; 2]) {
        self.offset = offset.map(finite);
        self.target_offset = self.offset;
        self.gliding = false;
    }

    /// 有効な軸の目標へ `delta` を積む。ドラッグ中・Reduced では即時移動する。
    pub(super) fn scroll_by(&mut self, axis: ScrollAxis, delta: f32) {
        if !self.axes.enables(axis) {
            return;
        }
        if !self.gliding {
            self.target_offset = self.offset;
        }
        let next = pick(axis, self.target_offset) + finite(delta);
        put(&mut self.target_offset, axis, next);
        if self.preference.is_reduced() || self.drag.is_some() {
            self.offset = self.target_offset;
            self.gliding = false;
        } else {
            self.gliding = true;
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
        self.target_offset = self.offset;
        self.gliding = false;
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
        self.target_offset = self.offset;
        self.gliding = false;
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
