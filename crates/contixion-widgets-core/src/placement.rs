//! 浮かせる面 (Menu, Popover 等) の配置関数。
//!
//! 座標は論理 px で、原点は画面の左上。`anchor` は [x, y, 幅, 高さ]。`size` は面の [幅, 高さ]。
//!
//! 規則:
//! 1. 主軸 (`Bottom`, `Top` は縦、`Left`, `Right` は横): `placement` の側へ `offset` だけ離して置く。
//!    22 値の `placement` は側だけを使う。物理方向と論理方向 (`Start`, `End`) は左から右の文脈で同一視する。
//!    画面に収まらなければ反対側へ反転する。反転後も収まらなければ、`placement` の側のまま画面内へ固定する。
//! 2. 交差軸: `anchor` の始端 (左・上) へ揃える。収まらなければ終端 (右・下) へ揃える。
//!    それでも収まらなければ画面内へ固定する。`placement` の交差軸の指定 (`*Left`, `*End` 等) は未対応。
//!    返す `PopoverPlacement` は主軸の結果だけを表す (`Top`, `Bottom`, `Left`, `Right`)。
//! 3. 画面より大きい面は、主軸・交差軸とも 0 へ固定する。非数の入力は画面内への固定へ落ちる。

use contixion_design_data::components::PopoverPlacement;

/// 主軸の側。
#[derive(Clone, Copy, PartialEq, Eq)]
enum Side {
    Top,
    Bottom,
    Left,
    Right,
}

const fn side(placement: PopoverPlacement) -> Side {
    use PopoverPlacement as P;
    match placement {
        P::Top | P::TopLeft | P::TopRight | P::TopStart | P::TopEnd => Side::Top,
        P::Bottom | P::BottomLeft | P::BottomRight | P::BottomStart | P::BottomEnd => Side::Bottom,
        P::Left | P::LeftTop | P::LeftBottom | P::Start | P::StartTop | P::StartBottom => {
            Side::Left
        }
        P::Right | P::RightTop | P::RightBottom | P::End | P::EndTop | P::EndBottom => Side::Right,
    }
}

const fn placement_of(side: Side) -> PopoverPlacement {
    match side {
        Side::Top => PopoverPlacement::Top,
        Side::Bottom => PopoverPlacement::Bottom,
        Side::Left => PopoverPlacement::Left,
        Side::Right => PopoverPlacement::Right,
    }
}

const fn opposite(side: Side) -> Side {
    match side {
        Side::Bottom => Side::Top,
        Side::Top => Side::Bottom,
        Side::Left => Side::Right,
        Side::Right => Side::Left,
    }
}

const fn is_vertical(side: Side) -> bool {
    matches!(side, Side::Bottom | Side::Top)
}

/// 面の先頭が `position` にあるとき、長さ `size` の面が `[0, extent]` に収まる。
const fn fits(position: f32, size: f32, extent: f32) -> bool {
    position >= 0.0 && position + size <= extent
}

/// `[0, extent]` へ収まる位置。収まらない大きさでは 0。
const fn clamped(position: f32, size: f32, extent: f32) -> f32 {
    position.min(extent - size).max(0.0)
}

/// 主軸方向の面の先頭位置。
const fn main_start(
    side: Side,
    [x, y, width, height]: [f32; 4],
    [size_x, size_y]: [f32; 2],
    offset: f32,
) -> f32 {
    match side {
        Side::Bottom => y + height + offset,
        Side::Top => y - offset - size_y,
        Side::Right => x + width + offset,
        Side::Left => x - offset - size_x,
    }
}

/// 交差軸方向の面の先頭位置。始端揃え → 終端揃え → 画面内へ固定の順。
const fn cross_start(start: f32, anchor_len: f32, size: f32, extent: f32) -> f32 {
    let end = start + anchor_len - size;
    if fits(start, size, extent) {
        start
    } else if fits(end, size, extent) {
        end
    } else {
        clamped(start, size, extent)
    }
}

/// `anchor` に対する面の左上の位置と、採用した配置を返す。規則はモジュール文書を参照。
#[must_use]
pub const fn place(
    anchor: [f32; 4],
    size: [f32; 2],
    viewport: [f32; 2],
    placement: PopoverPlacement,
    offset: f32,
) -> ([f32; 2], PopoverPlacement) {
    let [anchor_x, anchor_y, anchor_width, anchor_height] = anchor;
    let [size_x, size_y] = size;
    let [viewport_x, viewport_y] = viewport;
    let preferred_side = side(placement);
    let vertical = is_vertical(preferred_side);
    let (main_size, main_extent) = if vertical {
        (size_y, viewport_y)
    } else {
        (size_x, viewport_x)
    };

    let preferred = main_start(preferred_side, anchor, size, offset);
    let flipped = main_start(opposite(preferred_side), anchor, size, offset);
    let (used, main) = if fits(preferred, main_size, main_extent) {
        (preferred_side, preferred)
    } else if fits(flipped, main_size, main_extent) {
        (opposite(preferred_side), flipped)
    } else {
        (preferred_side, clamped(preferred, main_size, main_extent))
    };

    let position = if vertical {
        [
            cross_start(anchor_x, anchor_width, size_x, viewport_x),
            main,
        ]
    } else {
        [
            main,
            cross_start(anchor_y, anchor_height, size_y, viewport_y),
        ]
    };
    (position, placement_of(used))
}
