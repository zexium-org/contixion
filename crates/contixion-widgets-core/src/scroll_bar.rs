//! `ScrollBar` ウィジェット。`ScrollView` の位置表示とつまみの描画に使う。
//!
//! SWC にスクロールバーはなく、寸法は定数である (D7)。`spec/scroll-bar.toml` の値と
//! このファイルの単体テストが一致を検証する。長さと位置の単位は論理 px。

use crate::tokens::{Scale, Theme};
use accesskit::{Node, Orientation, Role};

use crate::view::{self, View};

/// 太さ。
pub const THICKNESS: f32 = 8.0;
/// ポインタが乗っている間の太さ。
pub const THICKNESS_HOVER: f32 = 12.0;
/// つまみの最短長。
pub const THUMB_MIN: f32 = 24.0;

/// スクロールの軸。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScrollAxis {
    Horizontal,
    Vertical,
}

/// 走査順は水平、垂直。
pub const AXES: [ScrollAxis; 2] = [ScrollAxis::Horizontal, ScrollAxis::Vertical];

impl ScrollAxis {
    /// 交差する軸。
    pub(crate) const fn other(self) -> Self {
        match self {
            Self::Horizontal => Self::Vertical,
            Self::Vertical => Self::Horizontal,
        }
    }
}

/// `[x, y]` から `axis` の成分を取り出す。
#[must_use]
pub const fn pick(axis: ScrollAxis, [x, y]: [f32; 2]) -> f32 {
    match axis {
        ScrollAxis::Horizontal => x,
        ScrollAxis::Vertical => y,
    }
}

/// `[x, y]` の `axis` の成分を `value` にする。
pub const fn put(values: &mut [f32; 2], axis: ScrollAxis, value: f32) {
    let [x, y] = values;
    match axis {
        ScrollAxis::Horizontal => *x = value,
        ScrollAxis::Vertical => *y = value,
    }
}

/// 軸方向の最大オフセット。`content <= viewport` では 0。非数は 0 になる。
#[must_use]
pub const fn scroll_range(viewport: f32, content: f32) -> f32 {
    (content - viewport).max(0.0)
}

/// つまみの長さ = `clamp(track × viewport / content, THUMB_MIN, track)`。
/// `content <= viewport` では `track` 全体。`track < THUMB_MIN` では `track`。
#[must_use]
pub const fn thumb_len(track: f32, viewport: f32, content: f32) -> f32 {
    let track = track.max(0.0);
    if content <= viewport || content <= 0.0 {
        track
    } else {
        (track * viewport / content).max(THUMB_MIN).min(track)
    }
}

/// つまみの移動量 = `track − thumb_len`。
const fn thumb_travel(track: f32, viewport: f32, content: f32) -> f32 {
    (track.max(0.0) - thumb_len(track, viewport, content)).max(0.0)
}

/// `offset` に対するつまみの開始位置 (トラック先頭から)。
#[must_use]
pub const fn thumb_start(track: f32, viewport: f32, content: f32, offset: f32) -> f32 {
    let range = scroll_range(viewport, content);
    if range > 0.0 {
        (offset / range).clamp(0.0, 1.0) * thumb_travel(track, viewport, content)
    } else {
        0.0
    }
}

/// つまみの開始位置 `start` に対するオフセット。`thumb_start` の逆写像。
#[must_use]
pub const fn offset_at(track: f32, viewport: f32, content: f32, start: f32) -> f32 {
    let travel = thumb_travel(track, viewport, content);
    if travel > 0.0 {
        (start / travel).clamp(0.0, 1.0) * scroll_range(viewport, content)
    } else {
        0.0
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ScrollBarState {
    pub orientation: ScrollAxis,
    pub offset: f32,
    pub viewport: f32,
    pub content: f32,
    pub hovered: bool,
}

impl ScrollBarState {
    #[must_use]
    pub const fn new(orientation: ScrollAxis) -> Self {
        Self {
            orientation,
            offset: 0.0,
            viewport: 0.0,
            content: 0.0,
            hovered: false,
        }
    }

    #[must_use]
    pub const fn thickness(&self) -> f32 {
        if self.hovered {
            THICKNESS_HOVER
        } else {
            THICKNESS
        }
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::ScrollBar
    }

    #[must_use]
    pub fn accesskit_node(&self) -> Node {
        let mut node = Node::new(Role::ScrollBar);
        node.set_orientation(match self.orientation {
            ScrollAxis::Horizontal => Orientation::Horizontal,
            ScrollAxis::Vertical => Orientation::Vertical,
        });
        node.set_numeric_value(f64::from(self.offset));
        node.set_min_numeric_value(0.0);
        node.set_max_numeric_value(f64::from(scroll_range(self.viewport, self.content)));
        node
    }

    /// 長さ `track` のトラックと、その中のつまみ。`tags` は [トラック, つまみ] の `View::target`。
    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale, track: f32, tags: [Option<u32>; 2]) -> View {
        let thickness = self.thickness();
        let length = thumb_len(track, self.viewport, self.content);
        let start = thumb_start(track, self.viewport, self.content, self.offset);
        let (bar_size, thumb_size, thumb_at) = match self.orientation {
            ScrollAxis::Vertical => ([thickness, track], [thickness, length], [0.0, start]),
            ScrollAxis::Horizontal => ([track, thickness], [length, thickness], [start, 0.0]),
        };
        let (thumb_color, track_color) = if self.hovered {
            (view::gray(700, theme, scale), view::gray(200, theme, scale))
        } else {
            (view::gray(500, theme, scale), view::CLEAR)
        };
        let [track_tag, thumb_tag] = tags;
        let mut thumb = View::boxed()
            .size(thumb_size[0], thumb_size[1])
            .at(thumb_at[0], thumb_at[1])
            .radius(thickness / 2.0)
            .fill(thumb_color);
        thumb.target = thumb_tag;
        let mut bar = View::boxed()
            .size(bar_size[0], bar_size[1])
            .radius(thickness / 2.0)
            .fill(track_color)
            .with(thumb);
        bar.target = track_tag;
        bar
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(left: f32, right: f32) -> bool {
        (left - right).abs() < 1e-4
    }

    /// `spec/scroll-bar.toml` の `property` 行の直後にある `value = "<n>px"`。
    fn spec_px(property: &str) -> Option<f32> {
        let text = include_str!("../../../platform/extensions/tokens/platform.tokens.json");
        let needle = format!("scrollbar-{property}");
        let (_, rest) = text.split_once(&needle)?;
        let (_, after_val) = rest.split_once("\"value\": \"")?;
        let (val_str, _) = after_val.split_once('"')?;
        val_str.strip_suffix("px")?.parse().ok()
    }

    #[test]
    fn dimensions_equal_the_spec_table() {
        assert_eq!(spec_px("thickness"), Some(THICKNESS));
        assert_eq!(spec_px("thickness-hover"), Some(THICKNESS_HOVER));
        assert_eq!(spec_px("thumb-min-length"), Some(THUMB_MIN));
    }

    #[test]
    fn thumb_len_table() {
        let cases = [
            (100.0, 50.0, 100.0, 50.0),
            (100.0, 100.0, 400.0, 25.0),
            (100.0, 10.0, 1000.0, THUMB_MIN),
            (100.0, 100.0, 100.0, 100.0),
            (100.0, 100.0, 50.0, 100.0),
            (10.0, 10.0, 1000.0, 10.0),
            (-5.0, 10.0, 100.0, 0.0),
        ];
        for (track, viewport, content, expected) in cases {
            let actual = thumb_len(track, viewport, content);
            assert!(
                close(actual, expected),
                "track={track} viewport={viewport} content={content}: {actual} != {expected}"
            );
        }
    }

    #[test]
    fn thumb_start_and_offset_at_are_inverse() {
        let (track, viewport, content) = (100.0, 100.0, 400.0);
        for offset in [0.0, 60.0, 150.0, 300.0] {
            let start = thumb_start(track, viewport, content, offset);
            assert!(close(offset_at(track, viewport, content, start), offset));
        }
        assert!(close(thumb_start(track, viewport, content, 300.0), 75.0));
        assert!(close(offset_at(track, viewport, content, -10.0), 0.0));
        assert!(close(offset_at(track, viewport, content, 999.0), 300.0));
    }

    #[test]
    fn view_places_thumb_by_orientation_and_hover() {
        let mut state = ScrollBarState::new(ScrollAxis::Vertical);
        state.viewport = 100.0;
        state.content = 400.0;
        state.offset = 300.0;
        let at = |state: &ScrollBarState| {
            let bar = state.view(Theme::Light, Scale::Desktop, 100.0, [None, None]);
            let thumb = bar.children.first().map(|thumb| thumb.layout);
            (bar.layout.size, thumb.map(|n| (n.size, n.margin)))
        };
        let (bar, thumb) = at(&state);
        assert_eq!(bar, [THICKNESS, 100.0]);
        assert_eq!(thumb, Some(([THICKNESS, 25.0], [0.0, 75.0, 0.0, 0.0])));

        state.orientation = ScrollAxis::Horizontal;
        state.hovered = true;
        let (bar, thumb) = at(&state);
        assert_eq!(bar, [100.0, THICKNESS_HOVER]);
        assert_eq!(
            thumb,
            Some(([25.0, THICKNESS_HOVER], [75.0, 0.0, 0.0, 0.0]))
        );
    }

    #[test]
    fn accessibility_reports_numeric_range() {
        let mut state = ScrollBarState::new(ScrollAxis::Vertical);
        state.viewport = 100.0;
        state.content = 400.0;
        state.offset = 120.0;
        let node = state.accesskit_node();
        assert_eq!(node.role(), Role::ScrollBar);
        assert_eq!(node.numeric_value(), Some(120.0));
        assert_eq!(node.min_numeric_value(), Some(0.0));
        assert_eq!(node.max_numeric_value(), Some(300.0));
    }
}
