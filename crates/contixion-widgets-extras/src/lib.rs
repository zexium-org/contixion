//! contixion-widgets-extras: SDD で定義されない部品のウィジェット。
//!
//! SDD 部品から参照されない部品を置く。基盤は contixion-widgets-core、SDD 部品は contixion-widgets を使う。
//!
//! 構築は contixion-widgets と同じく、`new` / `Default` に consuming な `with_*` を重ねる。
//! hover・focus 等の実行時状態は `with_*` を持たない。
#![allow(
    clippy::multiple_crate_versions,
    reason = "上流依存 (winit・ngpu・fontique 等) の重複版数で、本 crate では解消できない"
)]
#![allow(
    clippy::struct_excessive_bools,
    reason = "ウィジェット状態の disabled / hovered / pressed / focused 等は独立した真偽値"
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
