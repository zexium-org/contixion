//! contixion-widgets-core: shared widget foundations not defined by SDD.
#![allow(
    clippy::multiple_crate_versions,
    reason = "duplicate versions come from upstream dependencies (winit, ngpu, fontique, ...) and cannot be fixed here"
)]
#![allow(
    clippy::struct_excessive_bools,
    reason = "widget states such as disabled / hovered / pressed / focused are independent booleans"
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
