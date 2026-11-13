//! contixion-widgets: Spectrum Web Components 準拠ウィジェット。
//!
//! 実装順序 (§10):
//!   W1: Icon, Divider, Button, ActionButton, Link, StatusLight, Badge, ProgressBar, ProgressCircle
//!   W2: TextField, Checkbox, Radio, Switch, Slider, NumberField, Search, FieldLabel, HelpText
//!   W3: Overlay, Popover, Tooltip, Menu, Picker, Combobox, Dialog, Toast, Tray
//!   W4: Tabs, Accordion, Sidenav, TopNav, Breadcrumbs, SplitView, Table, Card, Avatar
//!   W5: ColorArea, ColorSlider, ColorWheel, ColorField, Swatch, SwatchGroup

pub mod action_button;
pub mod badge;
pub mod button;
pub mod common;
pub mod divider;
pub mod icon;
pub mod link;
pub mod progress_bar;
pub mod progress_circle;
pub mod status_light;

pub use action_button::{ActionButton, ActionButtonAction, ActionButtonState};
pub use badge::{BadgeState, BadgeVariant};
pub use button::{
    Button, ButtonAction, ButtonState, ButtonStaticColor, ButtonTreatment, ButtonVariant,
};
pub use common::Size;
pub use divider::{DividerOrientation, DividerState};
pub use icon::IconState;
pub use link::{Link, LinkAction, LinkState, LinkVariant};
pub use progress_bar::{ProgressBar, ProgressBarAction, ProgressBarState};
pub use progress_circle::{ProgressCircle, ProgressCircleAction, ProgressCircleState};
pub use status_light::{StatusLightState, StatusLightVariant};
