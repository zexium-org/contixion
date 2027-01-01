//! Combobox (SDD `combo-box`). The value lives in `input`; `options.value` is unused.
//!
//! Items containing the input are listed; navigation skips disabled ones and does not wrap.
//! `is_read_only` blocks editing, opening and selection only.

mod action;
mod state;
mod view;

#[cfg(test)]
mod tests;

pub use action::{Combobox, ComboboxAction};
pub use state::{ComboboxItem, ComboboxState};
