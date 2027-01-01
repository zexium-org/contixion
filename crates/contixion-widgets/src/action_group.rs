//! `ActionGroup` (SDD). `ToggleButtonGroup` and `ActionButtonGroup` differ only in default
//! `selects`.
//!
//! The group owns selection and focus; item `selected` / `focused` are derived when drawing.
//! Arrow keys skip disabled items and do not wrap.
//! With `overflowMode = collapse`, items that do not fit move into an overflow menu; the host
//! supplies width and text measurement via `fit` or `view_with`. Before that, all items are shown
//! and also listed in the menu. Vertical groups never collapse.

mod action;
mod state;
mod view;

#[cfg(test)]
mod tests;

pub use action::{ActionGroup, ActionGroupAction};
pub use state::ActionGroupState;
