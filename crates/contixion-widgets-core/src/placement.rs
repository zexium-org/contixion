//! Placement of floating surfaces, in logical px.
//!
//! Main axis: place on the `placement` side at `offset`, flipping if it does not fit, else clamp.
//! Cross axis: align to the anchor start, else end, else clamp. Cross-axis placements are
//! unsupported.

use contixion_design_data::components::PopoverPlacement;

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

const fn fits(position: f32, size: f32, extent: f32) -> bool {
    position >= 0.0 && position + size <= extent
}

const fn clamped(position: f32, size: f32, extent: f32) -> f32 {
    position.min(extent - size).max(0.0)
}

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
