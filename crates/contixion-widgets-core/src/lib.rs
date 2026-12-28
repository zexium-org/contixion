//! contixion-widgets-core: ウィジェット共通基盤。
//!
//! SDD で定義されないが、SDD で定義された部品から参照される型と関数。
//! `View` と寸法・色の解決、ホスト、スクロール、選択、仮想化、配置を持つ。
#![allow(
    clippy::multiple_crate_versions,
    reason = "上流依存 (winit・ngpu・fontique 等) の重複版数で、本 crate では解消できない"
)]
#![allow(
    clippy::struct_excessive_bools,
    reason = "ウィジェット状態の disabled / hovered / pressed / focused 等は独立した真偽値"
)]

pub mod common;
pub mod host;
pub mod interactive;
pub mod motion;
pub mod num;
pub mod palette;
pub mod placement;
pub mod scroll_bar;
pub mod scroll_view;
pub mod selection;
pub mod tokens;
pub mod view;
pub mod virtual_list;

mod size_conversions;

pub use common::Size;
#[doc(hidden)]
pub use contixion_core::Reducer as __Reducer;
pub use host::{PointerCapture, Target, hit_test};
pub use interactive::Interactive;
pub use motion::{
    BlendTransition, EMPHASIS_DURATION, ENTER_DURATION, EXIT_DURATION, Easing, LOADING_DURATION,
    Lerp, MotionPreference, MotionRole, Presence, TRANSITION_DURATION, Tween, advance_tweens,
};
pub use palette::Palette;
pub use placement::place;
pub use scroll_bar::{ScrollAxis, ScrollBarState};
pub use scroll_view::{
    ScrollAxes, ScrollDir, ScrollPart, ScrollView, ScrollViewAction, ScrollViewState,
};
pub use selection::{Selection, SelectionAction, SelectionMode};
pub use view::{
    Aria, Built, FieldStyle, IconRun, Measure, Placed, PlacedAria, PlacedIcon, TextRun, View,
};
pub use virtual_list::{FocusMove, OVERSCAN, spacer_heights, visible_range};
