//! Widget-agnostic pointer handling.

mod activate;
mod menu;
mod ordinal;
#[cfg(test)]
mod tests;

pub use activate::{Activatable, Draggable, SidePress};
pub use menu::MenuSurface;
pub use ordinal::{
    ItemInteractive, Ordinal, accordion_item, calendar_hit, crumb_index, equal_cell, fraction,
    turn_at,
};
