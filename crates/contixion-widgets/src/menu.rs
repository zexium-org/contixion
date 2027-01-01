//! Menu (SDD) and floating submenu rendering.
//!
//! `open_submenu` is the path of open submenus; `focused` refers to the innermost level.
//! Arrows do not wrap. `Escape` / `Dismiss` close the innermost level, or set `dismissed` at root.
//! Selection follows `selectionMode`; `checked` toggles regardless. Typeahead resets after 1 s.
//! Only the root level scrolls: the host sends `ScrollViewAction::measured` via
//! `MenuAction::Scroll`
//! and calls `reveal_focused` after key navigation.

use std::ops::{Deref, DerefMut};
use std::time::Duration;

use crate::tokens::{Scale, Theme, TokenName, token_by_name};
use accesskit::{HasPopup, Node as AccessNode, NodeId as AccessNodeId, Role};
use contixion_core::{Effect, EffectId, Reducer};
use contixion_design_data::components::{MenuOptions, MenuSelectionMode};
use contixion_icons::IconName;
use contixion_input::Key;
use contixion_layout::compute;
use contixion_widgets_core::{MotionPreference, Presence};

use crate::common::{Size, resolve_color_or, resolve_length_or};
use crate::placement::place;
use crate::popover::PopoverPlacement;
use crate::scroll_view::{ScrollPart, ScrollView, ScrollViewAction, ScrollViewState};
use crate::selection::SelectionMode;
use crate::view::{self, Measure, View};

mod action;
mod item;
mod presence;
mod render;
mod state;

#[cfg(test)]
mod tests;

pub use action::{Menu, MenuAction};
use item::*;
pub use item::{MenuItemData, MenuItemKind};
pub use render::{MenuPart, MenuSite};
pub use state::MenuState;
