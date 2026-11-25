//! contixion-widgets: Spectrum Web Components 準拠ウィジェット。
//!
//! 実装順序 (§10):
//!   W1: Icon, Divider, Button, `ActionButton`, Link, `StatusLight`, Badge, `ProgressBar`, `ProgressCircle`
//!   W2: `TextField`, Checkbox, Radio, Switch, Slider, `NumberField`, Search, `FieldLabel`, `HelpText`
//!   W3: Overlay, Popover, Tooltip, Menu, Picker, Combobox, Dialog, Toast, Tray
//!   W4: Tabs, Accordion, Sidenav, `TopNav`, Breadcrumbs, `SplitView`, Table, Card, Avatar
//!   W5: `ColorArea`, `ColorSlider`, `ColorWheel`, `ColorField`, Swatch, `SwatchGroup`
//!   M1: `ScrollView`, `ScrollBar`
//!   M4: `Menu` 拡張, `ContextMenu`, `ActionMenu`, `MenuBar`, `place`, `OverlayStack`
//!   M3: `Selection`, `ActionGroup` (`ToggleButtonGroup`, `ActionButtonGroup`), `ButtonGroup`, `ActionBar`, `CloseButton`
//!   M5: `visible_range` (仮想化), `ListView`, `TreeView`, `Table` の仮想化
//!   M6: `RangeSlider`
//!   M7: `Meter`, `LevelMeter`
//!   M8: `Dropzone`
//!   M9: `AlertBanner`, `AlertDialog`, `Underlay`, `Modal`, `ContextualHelp`, `FieldGroup`, `Tags`, `InfieldButton` (`ClearButton`, `PickerButton`)
//!   Extended: `Coachmark`, `ColorHandle`, `ColorLoupe`, `IllustratedMessage`, `Thumbnail`
#![allow(
    clippy::multiple_crate_versions,
    reason = "上流依存 (winit・wgpu・fontique 等) の重複版数で、本 crate では解消できない"
)]
#![expect(
    clippy::struct_excessive_bools,
    reason = "ウィジェット状態の disabled / hovered / pressed / focused 等は独立した真偽値"
)]

mod mapping;
mod num;
pub mod tokens;

mod action_button;
mod badge;
mod button;
mod common;
mod divider;
mod dropzone;
mod icon;
mod link;
mod progress_bar;
mod progress_circle;
mod status_light;

mod checkbox;
mod field_label;
mod help_text;
mod number_field;
mod radio;
mod search;
mod slider;
mod switch;
mod text_field;

mod combobox;
mod dialog;
mod menu;
mod overlay;
mod picker;
mod popover;
mod toast;
mod tooltip;
mod tray;

mod accordion;
mod avatar;
mod breadcrumbs;
mod card;
mod sidenav;
mod split_view;
mod table;
mod tabs;
mod top_nav;

pub mod host;
pub mod view;

mod scroll_bar;
mod scroll_view;

mod action_bar;
mod action_group;
mod action_menu;
mod button_group;
mod close_button;
mod context_menu;
mod list_view;
mod menu_bar;
mod placement;
mod selection;
mod tree_view;
mod virtual_list;

mod range_slider;

mod level_meter;
mod meter;

mod alert_banner;
mod alert_dialog;
mod contextual_help;
mod field_group;
mod infield_button;
mod modal;
mod tags;

mod coachmark;
mod color_area;
mod color_field;
mod color_handle;
mod color_loupe;
mod color_slider;
mod color_wheel;
mod illustrated_message;
mod swatch;
mod swatch_group;
mod thumbnail;

pub use action_button::{ActionButton, ActionButtonAction, ActionButtonState};
pub use badge::{BadgeState, BadgeVariant};
pub use button::{
    Button, ButtonAction, ButtonState, ButtonStaticColor, ButtonTreatment, ButtonVariant,
};
pub use common::Size;
pub use contixion_icons::IconName;
pub use contixion_input::{Key, Modifiers};
pub use divider::{DividerOrientation, DividerState};
pub use host::{PointerCapture, Target, hit_test};
pub use icon::IconState;
pub use link::{Link, LinkAction, LinkState, LinkVariant};
pub use mapping::*;
pub use progress_bar::{ProgressBar, ProgressBarAction, ProgressBarState};
pub use progress_circle::{ProgressCircle, ProgressCircleAction, ProgressCircleState};
pub use status_light::{StatusLightState, StatusLightVariant};
pub use view::{Built, FieldStyle, IconRun, Measure, Placed, PlacedIcon, TextRun, View};

pub use checkbox::{Checkbox, CheckboxAction, CheckboxState};
pub use field_label::{FieldLabel, FieldLabelAction, FieldLabelState};
pub use help_text::{HelpText, HelpTextAction, HelpTextState, HelpTextVariant};
pub use number_field::{NumberField, NumberFieldAction, NumberFieldState};
pub use radio::{Radio, RadioAction, RadioState};
pub use search::{Search, SearchAction, SearchState};
pub use slider::{Slider, SliderAction, SliderState};
pub use switch::{Switch, SwitchAction, SwitchState};
pub use text_field::{TextField, TextFieldAction, TextFieldState};

pub use action_menu::{ActionMenu, ActionMenuAction, ActionMenuState};
pub use combobox::{Combobox, ComboboxAction, ComboboxState};
pub use context_menu::{ContextMenu, ContextMenuAction, ContextMenuState};
pub use dialog::{Dialog, DialogAction, DialogState};
pub use menu::{Menu, MenuAction, MenuItemData, MenuItemKind, MenuPart, MenuSite, MenuState};
pub use menu_bar::{MenuBar, MenuBarAction, MenuBarState};
pub use overlay::{
    Overlay, OverlayAction, OverlayLayer, OverlayStack, OverlayStackAction, OverlayStackState,
    OverlayState,
};
pub use picker::{Picker, PickerAction, PickerState};
pub use placement::place;
pub use popover::{Popover, PopoverAction, PopoverPlacement, PopoverState};
pub use toast::{Toast, ToastAction, ToastState};
pub use tooltip::{Tooltip, TooltipAction, TooltipPlacement, TooltipState};
pub use tray::{Tray, TrayAction, TrayState};

pub use accordion::{Accordion, AccordionAction, AccordionItem, AccordionState};
pub use avatar::{Avatar, AvatarAction, AvatarSize, AvatarState};
pub use breadcrumbs::{BreadcrumbItem, Breadcrumbs, BreadcrumbsAction, BreadcrumbsState};
pub use card::{Card, CardAction, CardState};
pub use sidenav::{Sidenav, SidenavAction, SidenavItem, SidenavState};
pub use split_view::{SplitView, SplitViewAction, SplitViewState};
pub use table::{Table, TableAction, TableDensity, TablePart, TableState};
pub use tabs::{TabItem, Tabs, TabsAction, TabsState};
pub use top_nav::{TopNav, TopNavAction, TopNavItem, TopNavState};

pub use action_bar::{ActionBar, ActionBarAction, ActionBarState};
pub use action_group::{ActionGroup, ActionGroupAction, ActionGroupState};
pub use button_group::{ButtonGroup, ButtonGroupAction, ButtonGroupState};
pub use close_button::{CloseButton, CloseButtonAction, CloseButtonState};
pub use list_view::{ListView, ListViewAction, ListViewPart, ListViewState};
pub use selection::{Selection, SelectionAction, SelectionMode};
pub use tree_view::{TreeRowMeta, TreeView, TreeViewAction, TreeViewPart, TreeViewState};
pub use virtual_list::{FocusMove, OVERSCAN, spacer_heights, visible_range};

pub use scroll_bar::{ScrollAxis, ScrollBarState};
pub use scroll_view::{
    ScrollAxes, ScrollDir, ScrollPart, ScrollView, ScrollViewAction, ScrollViewState,
};

pub use range_slider::{RangeHandle, RangeSlider, RangeSliderAction, RangeSliderState};

pub use alert_banner::{AlertBanner, AlertBannerAction, AlertBannerState, AlertBannerVariant};
pub use alert_dialog::{AlertDialog, AlertDialogAction, AlertDialogState, AlertDialogVariant};
pub use contextual_help::{
    ContextualHelp, ContextualHelpAction, ContextualHelpState, ContextualHelpVariant,
};
pub use dropzone::{Dropzone, DropzoneAction, DropzoneState, FILES};
pub use field_group::{FieldGroup, FieldGroupAction, FieldGroupLayout, FieldGroupState};
pub use infield_button::{
    InfieldButton, InfieldButtonAction, InfieldButtonKind, InfieldButtonState,
};
pub use level_meter::{LevelMeter, LevelMeterAction, LevelMeterState};
pub use meter::{Meter, MeterAction, MeterState, MeterVariant};
pub use modal::{
    Modal, ModalAction, ModalKind, ModalState, Underlay, UnderlayAction, UnderlayState,
};
pub use tags::{TagItem, Tags, TagsAction, TagsState};

pub use coachmark::{Coachmark, CoachmarkAction, CoachmarkState};
pub use color_area::{ColorArea, ColorAreaAction, ColorAreaState};
pub use color_field::{ColorField, ColorFieldAction, ColorFieldState};
pub use color_handle::{ColorHandle, ColorHandleAction, ColorHandleState};
pub use color_loupe::{ColorLoupe, ColorLoupeAction, ColorLoupeState};
pub use color_slider::{ColorSlider, ColorSliderAction, ColorSliderState};
pub use color_wheel::{ColorWheel, ColorWheelAction, ColorWheelState};
pub use illustrated_message::IllustratedMessageState;
pub use swatch::{Swatch, SwatchAction, SwatchState};
pub use swatch_group::{SwatchGroup, SwatchGroupAction, SwatchGroupItem, SwatchGroupState};
pub use thumbnail::{Thumbnail, ThumbnailAction, ThumbnailState};
