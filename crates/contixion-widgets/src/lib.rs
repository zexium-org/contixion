//! contixion-widgets: Spectrum Web Components 準拠ウィジェット。
//!
//! 実装順序 (§10):
//!   W1: Icon, Divider, Button, ActionButton, Link, StatusLight, Badge, ProgressBar, ProgressCircle
//!   W2: TextField, Checkbox, Radio, Switch, Slider, NumberField, Search, FieldLabel, HelpText
//!   W3: Overlay, Popover, Tooltip, Menu, Picker, Combobox, Dialog, Toast, Tray
//!   W4: Tabs, Accordion, Sidenav, TopNav, Breadcrumbs, SplitView, Table, Card, Avatar
//!   W5: ColorArea, ColorSlider, ColorWheel, ColorField, Swatch, SwatchGroup

// W1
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

// W2
pub mod checkbox;
pub mod field_label;
pub mod help_text;
pub mod number_field;
pub mod radio;
pub mod search;
pub mod slider;
pub mod switch;
pub mod text_field;

// W3
pub mod combobox;
pub mod dialog;
pub mod menu;
pub mod overlay;
pub mod picker;
pub mod popover;
pub mod toast;
pub mod tooltip;
pub mod tray;

// W1 re-exports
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

// W2 re-exports
pub use checkbox::{Checkbox, CheckboxAction, CheckboxState};
pub use field_label::{FieldLabel, FieldLabelAction, FieldLabelState, SideAligned};
pub use help_text::{HelpText, HelpTextAction, HelpTextState, HelpTextVariant};
pub use number_field::{NumberField, NumberFieldAction, NumberFieldState};
pub use radio::{Radio, RadioAction, RadioState};
pub use search::{Search, SearchAction, SearchState};
pub use slider::{Slider, SliderAction, SliderState};
pub use switch::{Switch, SwitchAction, SwitchState};
pub use text_field::{TextField, TextFieldAction, TextFieldState};

// W3 re-exports
pub use combobox::{Combobox, ComboboxAction, ComboboxState};
pub use dialog::{Dialog, DialogAction, DialogState};
pub use menu::{Menu, MenuAction, MenuItemData, MenuState};
pub use overlay::{Overlay, OverlayAction, OverlayState};
pub use picker::{Picker, PickerAction, PickerState};
pub use popover::{Popover, PopoverAction, PopoverPlacement, PopoverState};
pub use toast::{Toast, ToastAction, ToastState};
pub use tooltip::{Tooltip, TooltipAction, TooltipPlacement, TooltipState};
pub use tray::{Tray, TrayAction, TrayState};
