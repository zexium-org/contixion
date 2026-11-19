//! 固定行高の仮想化 (D5)。
//!
//! 行 `i` の上端は `i * row_height`。表示領域 `[offset, offset + viewport)` と交わる行に、前後 `overscan` 行を加えた範囲を返す。
//! 範囲外の行は上下のスペーサ (高さ `start * row_height` と `(count - end) * row_height`) が占める。
//!
//! 不変条件:
//! - 返す範囲は `0..=count` に収まり、`start <= end`。
//! - `row_height` が有限の正値で、`offset` が有限のとき、表示領域と交わる全ての行が範囲に入る。
//! - `row_height` が有限の正値でないとき、範囲は空。`offset` と `viewport` は非数・無限大・負値を 0 として扱う。

use std::ops::Range;

use crate::num::{f32_usize, usize_f32};

/// 表示領域の外側に生成する行数の既定値。
pub const OVERSCAN: usize = 2;

/// 行の焦点移動の向き。`ListView` と `TreeView` が共有する。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FocusMove {
    Up,
    Down,
    Home,
    End,
}

/// 長さ。非数・無限大・負値は 0。
const fn length(value: f32) -> f32 {
    if value.is_finite() {
        value.max(0.0)
    } else {
        0.0
    }
}

/// 表示領域と交わる行 + 前後 `overscan` 行。
#[must_use]
pub fn visible_range(
    offset: f32,
    viewport: f32,
    row_height: f32,
    count: usize,
    overscan: usize,
) -> Range<usize> {
    if !(row_height.is_finite() && row_height > 0.0) {
        return 0..0;
    }
    let (top, extent) = (length(offset), length(viewport));
    let first = f32_usize((top / row_height).floor()).min(count);
    let last = f32_usize(((top + extent) / row_height).ceil()).min(count);
    first.saturating_sub(overscan)..last.saturating_add(overscan).min(count)
}

/// `range` の外側の上下のスペーサ高さ `(上, 下)`。
#[must_use]
pub fn spacer_heights(range: &Range<usize>, row_height: f32, count: usize) -> (f32, f32) {
    (
        usize_f32(range.start) * row_height,
        usize_f32(count.saturating_sub(range.end)) * row_height,
    )
}

/// `focused` を `step` で動かした先。端で止まる。`None` からは `Down` / `Home` が先頭、`Up` / `End` が末尾。
#[must_use]
pub fn moved_focus(focused: Option<usize>, count: usize, step: FocusMove) -> Option<usize> {
    let last = count.checked_sub(1)?;
    Some(match (step, focused) {
        (FocusMove::Home, _) | (FocusMove::Down, None) => 0,
        (FocusMove::End, _) | (FocusMove::Up, None) => last,
        (FocusMove::Up, Some(index)) => index.saturating_sub(1),
        (FocusMove::Down, Some(index)) => index.saturating_add(1).min(last),
    })
}

/// 内容座標で行 `index` を窓へ入れるための矩形 `[x0, y0, x1, y1]`。
#[must_use]
pub fn row_rect(index: usize, row_height: f32, width: f32) -> [f32; 4] {
    let top = usize_f32(index) * row_height;
    [0.0, top, width, top + row_height]
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    /// (名前, `offset`, `viewport`, `row_height`, `count`, `overscan`, 期待する範囲)。
    type Case = (&'static str, f32, f32, f32, usize, usize, Range<usize>);

    #[test]
    fn visible_range_table() {
        let cases: [Case; 14] = [
            ("先頭", 0.0, 100.0, 10.0, 1000, 0, 0..10),
            (
                "overscan は先頭で 0 に止まる",
                0.0,
                100.0,
                10.0,
                1000,
                2,
                0..12,
            ),
            ("途中は前後へ広がる", 55.0, 100.0, 10.0, 1000, 2, 3..18),
            ("行境界ちょうどの上端", 50.0, 100.0, 10.0, 1000, 0, 5..15),
            (
                "末尾は count に止まる",
                9_950.0,
                100.0,
                10.0,
                1000,
                2,
                993..1000,
            ),
            (
                "offset が範囲外でも範囲は count 以内",
                1.0e9,
                100.0,
                10.0,
                1000,
                2,
                998..1000,
            ),
            ("行数 0", 0.0, 100.0, 10.0, 0, 2, 0..0),
            ("表示領域 0", 30.0, 0.0, 10.0, 100, 0, 3..3),
            ("負の offset は 0", -50.0, 100.0, 10.0, 100, 0, 0..10),
            ("NaN の offset は 0", f32::NAN, 100.0, 10.0, 100, 0, 0..10),
            (
                "無限大の viewport は 0",
                0.0,
                f32::INFINITY,
                10.0,
                100,
                0,
                0..0,
            ),
            ("行高 0 は空", 0.0, 100.0, 0.0, 100, 2, 0..0),
            ("負の行高は空", 0.0, 100.0, -10.0, 100, 2, 0..0),
            (
                "overscan が桁外れでも溢れない",
                0.0,
                100.0,
                10.0,
                5,
                usize::MAX,
                0..5,
            ),
        ];
        for (name, offset, viewport, row_height, count, overscan, expected) in cases {
            assert_eq!(
                visible_range(offset, viewport, row_height, count, overscan),
                expected,
                "{name}"
            );
        }
    }

    #[test]
    fn spacers_fill_the_rest() {
        let range = 3..18;
        assert_eq!(spacer_heights(&range, 10.0, 1000), (30.0, 9_820.0));
        assert_eq!(spacer_heights(&(0..0), 10.0, 0), (0.0, 0.0));
    }

    #[test]
    fn focus_moves_stop_at_the_ends() {
        use FocusMove::{Down, End, Home, Up};
        let cases: [(Option<usize>, usize, FocusMove, Option<usize>); 10] = [
            (None, 5, Down, Some(0)),
            (None, 5, Up, Some(4)),
            (Some(2), 5, Down, Some(3)),
            (Some(2), 5, Up, Some(1)),
            (Some(4), 5, Down, Some(4)),
            (Some(0), 5, Up, Some(0)),
            (Some(2), 5, Home, Some(0)),
            (Some(2), 5, End, Some(4)),
            (None, 0, Down, None),
            (Some(9), 5, Down, Some(4)),
        ];
        for (focused, count, step, expected) in cases {
            assert_eq!(moved_focus(focused, count, step), expected);
        }
    }

    #[test]
    fn row_rect_is_in_content_coordinates() {
        assert_eq!(row_rect(3, 40.0, 200.0), [0.0, 120.0, 200.0, 160.0]);
    }

    proptest! {
        /// `overscan >= 1` が `f32` の除算の丸め (最大 1 行) を吸収する。
        #[test]
        fn range_covers_the_viewport(
            offset in 0.0_f32..1.0e6,
            viewport in 0.0_f32..2_000.0,
            row_height in 1.0_f32..200.0,
            count in 0_usize..100_000,
            overscan in 1_usize..8,
        ) {
            let range = visible_range(offset, viewport, row_height, count, overscan);
            prop_assert!(range.start <= range.end && range.end <= count);
            let rows = (0..count).filter(|&row| {
                let top = usize_f32(row) * row_height;
                top < offset + viewport && top + row_height > offset
            });
            for row in rows.take(4096) {
                prop_assert!(range.contains(&row), "row {} range {:?}", row, range);
            }
        }

        #[test]
        fn range_length_is_bounded(
            offset in 0.0_f32..1.0e6,
            viewport in 0.0_f32..2_000.0,
            row_height in 1.0_f32..200.0,
            count in 0_usize..100_000,
            overscan in 0_usize..8,
        ) {
            let range = visible_range(offset, viewport, row_height, count, overscan);
            let shown = f32_usize((viewport / row_height).ceil()) + 1;
            prop_assert!(range.len() <= shown + 1 + 2 * overscan);
        }
    }
}
