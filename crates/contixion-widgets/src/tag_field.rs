//! `TagField` (SDD `tag-field`).
//!
//! `Commit` adds the trimmed input unless empty or duplicate. `style` only affects `keyword`
//! drawing.
//! Filtering is done by the widget (case-insensitive, excluding existing tags); suggestion indices
//! refer to `matches`.

mod action;
mod state;
#[cfg(test)]
mod tests;
mod view;

pub use action::{TagField, TagFieldAction};
pub use state::TagFieldState;
