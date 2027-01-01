//! CPU reference implementation, using the same operation order as the `contixion-gpu` passes.
#![expect(
    clippy::suboptimal_flops,
    reason = "no mul_add, to keep the same operation order as the GPU passes"
)]

mod measure;
mod place;
#[cfg(test)]
mod tests;

use crate::node::{AUTO, ClipRect, LayoutKind, LayoutRect, NONE};
use crate::tree::Tree;

use measure::{lane, level_order, measure, set};
use place::place;

pub struct Layout {
    pub rects: Vec<LayoutRect>,
    pub clips: Vec<ClipRect>,
}

pub fn compute(tree: &Tree, viewport: [f32; 2]) -> Layout {
    let rects = layout(tree, viewport);
    let clips = clip(tree, &rects, viewport);
    Layout { rects, clips }
}

#[must_use]
pub fn layout(tree: &Tree, viewport: [f32; 2]) -> Vec<LayoutRect> {
    let nodes = &tree.nodes;
    let mut natural = vec![[0.0f32; 2]; nodes.len()];
    for level in tree.levels.iter().rev() {
        for &index in level_order(tree, *level) {
            let measured = measure(nodes, &tree.children, &natural, index as usize);
            if let Some(slot) = natural.get_mut(index as usize) {
                *slot = measured;
            }
        }
    }
    let mut rects = vec![
        LayoutRect {
            x: 0.0,
            y: 0.0,
            width: 0.0,
            height: 0.0
        };
        nodes.len()
    ];
    for level in &tree.levels {
        for &index in level_order(tree, *level) {
            let Some(node) = nodes.get(index as usize) else {
                continue;
            };
            if node.parent_index == NONE {
                let pick = |axis: usize| {
                    let extent = if lane(node.size, axis) == AUTO {
                        lane(viewport, axis)
                    } else {
                        lane(node.size, axis)
                    };
                    extent.max(lane(node.min, axis)).min(lane(node.max, axis))
                };
                set(
                    &mut rects,
                    index as usize,
                    LayoutRect {
                        x: 0.0,
                        y: 0.0,
                        width: pick(0),
                        height: pick(1),
                    },
                );
            }
            place(nodes, &tree.children, &natural, &mut rects, index as usize);
        }
    }
    rects
}

#[must_use]
pub fn clip(tree: &Tree, rects: &[LayoutRect], viewport: [f32; 2]) -> Vec<ClipRect> {
    let nodes = &tree.nodes;
    nodes
        .iter()
        .zip(&tree.paints)
        .zip(rects)
        .map(|((node, paint), rect)| {
            let mut bounds = [0.0, 0.0, lane(viewport, 0), lane(viewport, 1)];
            let mut ancestor = node.parent_index;
            // Public fields allow creating parent cycles after build, so walk at most as many
            // ancestors as nodes.
            let mut steps = nodes.len();
            while steps > 0 {
                steps -= 1;
                let Some(parent) = nodes.get(ancestor as usize) else {
                    break;
                };
                if parent.kind == LayoutKind::Clip as u32
                    && let Some(clipper) = rects.get(ancestor as usize)
                {
                    bounds[0] = bounds[0].max(clipper.x);
                    bounds[1] = bounds[1].max(clipper.y);
                    bounds[2] = bounds[2].min(clipper.x + clipper.width);
                    bounds[3] = bounds[3].min(clipper.y + clipper.height);
                }
                ancestor = parent.parent_index;
            }
            let painted = paint.bounds(rect);
            let visible = painted[2].min(bounds[2]) > painted[0].max(bounds[0])
                && painted[3].min(bounds[3]) > painted[1].max(bounds[1]);
            ClipRect {
                x0: bounds[0],
                y0: bounds[1],
                x1: bounds[2],
                y1: bounds[3],
                visible: u32::from(visible),
            }
        })
        .collect()
}
