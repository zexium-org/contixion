use crate::node::{AUTO, Align, Justify, LayoutKind, LayoutNode, LayoutRect};

use super::measure::{base_main, children, lane, oriented, set};

fn main_size(
    node: &LayoutNode,
    natural: [f32; 2],
    axis: usize,
    free: f32,
    grow: f32,
    shrink_weight: f32,
) -> f32 {
    let base = base_main(node, natural, axis);
    let size = if free > 0.0 && grow > 0.0 {
        base + free * node.grow / grow
    } else if free < 0.0 && shrink_weight > 0.0 {
        base + free * (node.shrink * base) / shrink_weight
    } else {
        base
    };
    size.max(lane(node.min, axis)).min(lane(node.max, axis))
}

pub(super) fn place(
    nodes: &[LayoutNode],
    list: &[u32],
    natural: &[[f32; 2]],
    rects: &mut [LayoutRect],
    index: usize,
) {
    let (Some(node), Some(&rect)) = (nodes.get(index), rects.get(index)) else {
        return;
    };
    let origin = [
        rect.x + node.padding[0] + node.border[0],
        rect.y + node.padding[1] + node.border[1],
    ];
    let inner = [
        (rect.width - (node.padding[0] + node.padding[2] + node.border[0] + node.border[2]))
            .max(0.0),
        (rect.height - (node.padding[1] + node.padding[3] + node.border[1] + node.border[3]))
            .max(0.0),
    ];

    if node.kind != LayoutKind::Stack as u32 {
        let shift = if node.kind == LayoutKind::Clip as u32 {
            node.scroll
        } else {
            [0.0; 2]
        };
        let origin = [origin[0] - shift[0], origin[1] - shift[1]];
        for child in children(nodes, list, natural, node) {
            let margin = child.node.margin;
            // Only `align: Stretch` expands unsized children, so that lower stacked layers do not
            // shrink and shift.
            let extent = |axis: usize| {
                if node.align == Align::Stretch as u32 && lane(child.node.size, axis) == AUTO {
                    (lane(inner, axis) - lane(margin, axis) - lane(margin, axis + 2))
                        .max(0.0)
                        .max(lane(child.node.min, axis))
                        .min(lane(child.node.max, axis))
                } else {
                    lane(child.natural, axis)
                }
            };
            set(
                rects,
                child.index,
                LayoutRect {
                    x: origin[0] + margin[0],
                    y: origin[1] + margin[1],
                    width: extent(0),
                    height: extent(1),
                },
            );
        }
        return;
    }

    place_stack(nodes, list, natural, rects, node, origin, inner);
}

fn place_stack(
    nodes: &[LayoutNode],
    list: &[u32],
    natural: &[[f32; 2]],
    rects: &mut [LayoutRect],
    node: &LayoutNode,
    origin: [f32; 2],
    inner: [f32; 2],
) {
    let main_axis = node.axis as usize;
    let cross_axis = 1 - main_axis;
    let (mut count, mut sum, mut grow, mut shrink_weight) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
    for child in children(nodes, list, natural, node) {
        let base = base_main(child.node, child.natural, main_axis);
        let margin = child.node.margin;
        sum += base + lane(margin, main_axis) + lane(margin, main_axis + 2);
        grow += child.node.grow;
        shrink_weight += child.node.shrink * base;
        count += 1.0;
    }
    let gaps = if count > 0.0 {
        node.gap * (count - 1.0)
    } else {
        0.0
    };
    let free = lane(inner, main_axis) - sum - gaps;

    let mut used = 0.0f32;
    for child in children(nodes, list, natural, node) {
        let margin = child.node.margin;
        used += main_size(
            child.node,
            child.natural,
            main_axis,
            free,
            grow,
            shrink_weight,
        ) + lane(margin, main_axis)
            + lane(margin, main_axis + 2);
    }
    let leftover = (lane(inner, main_axis) - used - gaps).max(0.0);
    let (mut pos, mut extra) = (0.0f32, 0.0f32);
    if node.justify == Justify::Center as u32 {
        pos = leftover / 2.0;
    } else if node.justify == Justify::End as u32 {
        pos = leftover;
    } else if node.justify == Justify::SpaceBetween as u32 && count > 1.0 {
        extra = leftover / (count - 1.0);
    }

    for child in children(nodes, list, natural, node) {
        let child_node = child.node;
        let margin = child_node.margin;
        let main_extent = main_size(
            child_node,
            child.natural,
            main_axis,
            free,
            grow,
            shrink_weight,
        );
        let avail =
            (lane(inner, cross_axis) - lane(margin, cross_axis) - lane(margin, cross_axis + 2))
                .max(0.0);
        let cross =
            if node.align == Align::Stretch as u32 && lane(child_node.size, cross_axis) == AUTO {
                avail
                    .max(lane(child_node.min, cross_axis))
                    .min(lane(child_node.max, cross_axis))
            } else {
                lane(child.natural, cross_axis)
            };
        let room = (lane(inner, cross_axis)
            - (cross + lane(margin, cross_axis) + lane(margin, cross_axis + 2)))
        .max(0.0);
        let offset = if node.align == Align::Center as u32 {
            room / 2.0
        } else if node.align == Align::End as u32 {
            room
        } else {
            0.0
        };
        let main_pos = lane(origin, main_axis) + pos + lane(margin, main_axis);
        let cross_pos = lane(origin, cross_axis) + offset + lane(margin, cross_axis);
        let [x, y] = oriented(main_axis, main_pos, cross_pos);
        let [width, height] = oriented(main_axis, main_extent, cross);
        set(
            rects,
            child.index,
            LayoutRect {
                x,
                y,
                width,
                height,
            },
        );
        pos +=
            lane(margin, main_axis) + main_extent + lane(margin, main_axis + 2) + node.gap + extra;
    }
}
