//! `TreeView` (SDD): takes host-flattened visible rows and builds only `visible_range` (D5).
//!
//! After an action that changes `expanded`, the host reflattens and sends `SetRows`.
//! `expanded` and `selection` persist for hidden rows; range and select-all cover visible rows
//! only.

mod action;
mod state;
#[cfg(test)]
mod tests;

pub use action::{TreeView, TreeViewAction};
pub use state::{TreeRowMeta, TreeViewPart, TreeViewState};
