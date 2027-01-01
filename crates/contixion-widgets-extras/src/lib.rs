//! contixion-widgets-extras: widgets not defined by SDD and not used by SDD components.
//! Runtime state such as hover and focus has no `with_*`.
#![allow(
    clippy::multiple_crate_versions,
    reason = "duplicate versions come from upstream dependencies (winit, ngpu, fontique, ...) and cannot be fixed here"
)]
#![allow(
    clippy::struct_excessive_bools,
    reason = "widget states such as disabled / hovered / pressed / focused are independent booleans"
)]

use contixion_widgets_core::{common, num, tokens, view};

mod action_menu;
mod asset;
mod color_field;
mod context_menu;
mod disclosure;
mod field_group;
mod icon;
mod level_meter;
mod menu_bar;
mod modal;
mod notification_badge;
mod overlay;
mod split_view;
mod top_nav;

pub use action_menu::{ActionMenu, ActionMenuAction, ActionMenuState};
pub use asset::{Asset, AssetAction, AssetKind, AssetState};
pub use color_field::{ColorField, ColorFieldAction, ColorFieldState};
pub use context_menu::{ContextMenu, ContextMenuAction, ContextMenuState};
pub use disclosure::{Disclosure, DisclosureAction, DisclosureState};
pub use field_group::{FieldGroup, FieldGroupAction, FieldGroupLayout, FieldGroupState};
pub use icon::IconState;
pub use level_meter::{LevelMeter, LevelMeterAction, LevelMeterState};
pub use menu_bar::{MenuBar, MenuBarAction, MenuBarState};
pub use modal::{
    Modal, ModalAction, ModalKind, ModalState, Underlay, UnderlayAction, UnderlayState,
};
pub use notification_badge::{
    NotificationBadge, NotificationBadgeAction, NotificationBadgeState, NotificationBadgeVariant,
};
pub use overlay::{
    Overlay, OverlayAction, OverlayLayer, OverlayStack, OverlayStackAction, OverlayStackState,
    OverlayState,
};
pub use split_view::{SplitView, SplitViewAction, SplitViewState};
pub use top_nav::{TopNav, TopNavAction, TopNavItem, TopNavState};
