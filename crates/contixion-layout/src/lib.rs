//! contixion-layout: UI tree, layout input (GPU buffer format) and CPU reference implementation.
//!
//! - Natural size (bottom-up): `size`, or content + padding + border if `AUTO`, clamped by
//!   `min`/`max`.
//! - Position: children are placed inside the parent's border and padding.
//! - Stack main axis: spare space is split by `grow`, deficits by `shrink` x basis.
//! - Root: the viewport if `AUTO`, at (0, 0).

mod cpu;
mod node;
mod tree;

pub use cpu::{Layout, clip, compute, layout};
pub use node::{
    AUTO, Align, Axis, ClipRect, FillSource, Justify, LayoutKind, LayoutNode, LayoutRect, NONE,
    Paint,
};
pub use tree::{NodeId, Tree, TreeBuilder, TreeError};
