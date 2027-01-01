//! `ScrollView`: moves content inside a clipped window. Units are logical px.
//!
//! `Wheel` / `Step` / `Page` scroll smoothly toward `target_offset`; other moves are immediate.
//! Invariant: `0 <= offset <= max(content - viewport, 0)` on enabled axes, 0 on disabled ones;
//! `settle` restores it after every action.

mod action;
mod state;
#[cfg(test)]
mod tests;

pub use action::{ScrollView, ScrollViewAction};
pub use state::{ScrollAxes, ScrollDir, ScrollPart, ScrollViewState};
