//! contixion-widgets: Spectrum Design Data で定義された部品のウィジェット。
//!
//! SDD 部品から参照される SDD 定義外の基盤は contixion-widgets-core、
//! それ以外の SDD 定義外の部品は contixion-widgets-extras に置く。
//!
//! 構築は `new` / `Default` に consuming な `with_*` を重ねる。`with_*` は意味のある
//! 公開 option・field ごとに用意し、`is_disabled` は `with_disabled` のように `is_` /
//! `has_` を落とし、`hide_label` は `with_hidden_label` とする。項目の追加は単数の
//! `with_item` (追加) と複数の `with_items` (置換)。hover・focus・押下・スクロール等の
//! 実行時状態と、別の field が保持する SDD option の影は `with_*` を持たない。
#![allow(
    clippy::multiple_crate_versions,
    reason = "上流依存 (winit・ngpu・fontique 等) の重複版数で、本 crate では解消できない"
)]
#![expect(
    clippy::struct_excessive_bools,
    reason = "ウィジェット状態の disabled / hovered / pressed / focused 等は独立した真偽値"
)]

use contixion_widgets_core::{common, placement, scroll_view, selection, virtual_list};

mod mapping;

mod action_button;
mod badge;
mod button;
mod divider;
mod dropzone;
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
mod table;
mod tabs;

mod action_bar;
mod action_group;
mod button_group;
mod close_button;
mod list_view;
mod tree_view;

mod range_slider;

pub mod meter;

mod alert_banner;
mod alert_dialog;
mod contextual_help;
mod infield_button;
mod tags;

mod date_time;
mod labelled;
mod segmented_field;

mod calendar;
mod checkbox_group;
mod date_field;
mod date_picker;
mod radio_group;
mod rating;
mod segmented_control;
mod select_box;
mod select_box_group;
mod tag_field;
mod text_area;
mod time_field;

mod avatar_group;
mod body;
mod card_horizontal;
mod code;
mod collection_card;
mod detail;
mod heading;
mod inline_alert;
mod steplist;
mod tag_group;
mod title;
mod typography;
mod user_card;

mod bar_panel;
mod bottom_navigation_android;
mod coach_indicator;
mod color_control;
mod field;
mod floating_action_button;
mod form_item;
mod in_field_progress_circle;
mod opacity_checkerboard;
mod scroll_zoom_bar;
mod stack_item;
mod standard_panel;
mod takeover_dialog;

mod coachmark;
mod color_area;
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
pub use contixion_design_data::OptionError;
pub use contixion_icons::IconName;
pub use contixion_input::{Key, Modifiers, TextInputAction};
pub use contixion_widgets_core::num;
pub use contixion_widgets_core::{
    Aria, Built, FieldStyle, FocusMove, IconRun, Interactive, Measure, OVERSCAN, Palette, Placed,
    PlacedAria, PlacedIcon, PointerCapture, ScrollAxes, ScrollAxis, ScrollBarState, ScrollDir,
    ScrollPart, ScrollView, ScrollViewAction, ScrollViewState, Selection, SelectionAction,
    SelectionMode, Size, Target, TextRun, View, hit_test, host, place, spacer_heights, tokens,
    view, visible_range,
};
pub use divider::{DividerOrientation, DividerState};
pub use link::{Link, LinkAction, LinkState, LinkVariant};
pub use mapping::*;
pub use progress_bar::{ProgressBar, ProgressBarAction, ProgressBarState};
pub use progress_circle::{ProgressCircle, ProgressCircleAction, ProgressCircleState};
pub use status_light::{StatusLightState, StatusLightVariant};

pub use checkbox::{Checkbox, CheckboxAction, CheckboxState};
pub use field_label::{FieldLabel, FieldLabelAction, FieldLabelState};
pub use help_text::{HelpText, HelpTextAction, HelpTextState, HelpTextVariant};
pub use number_field::{NumberField, NumberFieldAction, NumberFieldState};
pub use radio::{Radio, RadioAction, RadioState};
pub use search::{Search, SearchAction, SearchState};
pub use slider::{Slider, SliderAction, SliderState};
pub use switch::{Switch, SwitchAction, SwitchState};
pub use text_field::{TextField, TextFieldAction, TextFieldState};

pub use combobox::{Combobox, ComboboxAction, ComboboxItem, ComboboxState};
pub use dialog::{Dialog, DialogAction, DialogState};
pub use menu::{Menu, MenuAction, MenuItemData, MenuItemKind, MenuPart, MenuSite, MenuState};
pub use picker::{Picker, PickerAction, PickerState};
pub use popover::{Popover, PopoverAction, PopoverPlacement, PopoverState};
pub use toast::{Toast, ToastAction, ToastState};
pub use tooltip::{Tooltip, TooltipAction, TooltipPlacement, TooltipState};
pub use tray::{Tray, TrayAction, TrayState};

pub use accordion::{Accordion, AccordionAction, AccordionItem, AccordionState};
pub use avatar::{Avatar, AvatarAction, AvatarSize, AvatarState};
pub use breadcrumbs::{BreadcrumbItem, Breadcrumbs, BreadcrumbsAction, BreadcrumbsState};
pub use card::{Card, CardAction, CardState};
pub use sidenav::{Sidenav, SidenavAction, SidenavItem, SidenavState};
pub use table::{Table, TableAction, TableDensity, TablePart, TableState};
pub use tabs::{TAB_CLOSE_PART, TabItem, Tabs, TabsAction, TabsState};

pub use action_bar::{ActionBar, ActionBarAction, ActionBarState};
pub use action_group::{ActionGroup, ActionGroupAction, ActionGroupState};
pub use button_group::{ButtonGroup, ButtonGroupAction, ButtonGroupState};
pub use close_button::{CloseButton, CloseButtonAction, CloseButtonState};
pub use list_view::{ListView, ListViewAction, ListViewPart, ListViewState};
pub use tree_view::{TreeRowMeta, TreeView, TreeViewAction, TreeViewPart, TreeViewState};

pub use range_slider::{RangeHandle, RangeSlider, RangeSliderAction, RangeSliderState};

pub use alert_banner::{AlertBanner, AlertBannerAction, AlertBannerState, AlertBannerVariant};
pub use alert_dialog::{AlertDialog, AlertDialogAction, AlertDialogState, AlertDialogVariant};
pub use contextual_help::{
    ContextualHelp, ContextualHelpAction, ContextualHelpState, ContextualHelpVariant,
};
pub use dropzone::{Dropzone, DropzoneAction, DropzoneState, FILES};
pub use infield_button::{
    InfieldButton, InfieldButtonAction, InfieldButtonKind, InfieldButtonState,
};
pub use meter::{Meter, MeterAction, MeterState, MeterVariant};
pub use tags::{TagItem, Tags, TagsAction, TagsState};

pub use calendar::{
    Calendar, CalendarAction, CalendarHit, CalendarLabels, CalendarState, CalendarValue,
};
pub use checkbox_group::{CheckboxGroup, CheckboxGroupAction, CheckboxGroupState};
pub use date_field::{DateField, DateFieldAction, DateFieldState};
pub use date_picker::{DatePicker, DatePickerAction, DatePickerState};
pub use date_time::{CalendarDate, HourCycle, TimeOfDay, Weekday, YearMonth};
pub use radio_group::{RadioGroup, RadioGroupAction, RadioGroupState, TextDirection};
pub use rating::{MAX as RATING_MAX, Rating, RatingAction, RatingState};
pub use segmented_control::{
    SegmentItem, SegmentedControl, SegmentedControlAction, SegmentedControlState,
};
pub use segmented_field::{Precision, Segment, SegmentAction, SegmentedField};
pub use select_box::{SelectBox, SelectBoxAction, SelectBoxState};
pub use select_box_group::{
    SelectBoxGroup, SelectBoxGroupAction, SelectBoxGroupState, SelectBoxItem, SelectBoxMode,
};
pub use tag_field::{TagField, TagFieldAction, TagFieldState};
pub use text_area::{TextArea, TextAreaAction, TextAreaState};
pub use time_field::{TimeField, TimeFieldAction, TimeFieldState};

pub use coachmark::{Coachmark, CoachmarkAction, CoachmarkState};
pub use color_area::{ColorArea, ColorAreaAction, ColorAreaState};
pub use color_handle::{ColorHandle, ColorHandleAction, ColorHandleState};
pub use color_loupe::{ColorLoupe, ColorLoupeAction, ColorLoupeState};
pub use color_slider::{ColorSlider, ColorSliderAction, ColorSliderState};
pub use color_wheel::{ColorWheel, ColorWheelAction, ColorWheelState};
pub use illustrated_message::{
    IllustratedMessageOptions, IllustratedMessageScript, IllustratedMessageSize,
    IllustratedMessageState,
};
pub use swatch::{Swatch, SwatchAction, SwatchState};
pub use swatch_group::{SwatchGroup, SwatchGroupAction, SwatchGroupItem, SwatchGroupState};
pub use thumbnail::{Thumbnail, ThumbnailAction, ThumbnailState};

pub use avatar_group::{
    AvatarGroup, AvatarGroupAction, AvatarGroupOptions, AvatarGroupSize, AvatarGroupState,
};
pub use body::{BodyEmphasis, BodyFamily, BodyOptions, BodyScript, BodySize, BodyState};
pub use card_horizontal::{CardHorizontal, CardHorizontalAction, CardHorizontalState};
pub use code::{CodeEmphasis, CodeOptions, CodeScript, CodeSize, CodeState};
pub use collection_card::{CollectionCard, CollectionCardAction, CollectionCardState};
pub use detail::{
    DetailEmphasis, DetailFamily, DetailOptions, DetailScript, DetailSize, DetailState,
};
pub use heading::{
    HeadingEmphasis, HeadingFamily, HeadingOptions, HeadingScript, HeadingSize, HeadingState,
    HeadingWeight,
};
pub use inline_alert::{
    InLineAlertOptions, InLineAlertStyle, InLineAlertVariant, InlineAlert, InlineAlertAction,
    InlineAlertState,
};
pub use steplist::{
    StepItem, StepPhase, Steplist, SteplistAction, SteplistOptions, SteplistOrientation,
    SteplistSize, SteplistState, SteplistVariant,
};
pub use tag_group::{
    TagGroup, TagGroupAction, TagGroupLabelPosition, TagGroupOptions, TagGroupState,
};
pub use title::{TitleEmphasis, TitleFamily, TitleOptions, TitleScript, TitleSize, TitleState};
pub use user_card::{UserCard, UserCardAction, UserCardState};

pub use bar_panel::{BarPanelDensity, BarPanelOrientation, BarPanelState, BarPanelStyle};
pub use bottom_navigation_android::{
    BottomNavigationAndroid, BottomNavigationAndroidAction, BottomNavigationAndroidItem,
    BottomNavigationAndroidOptions, BottomNavigationAndroidState, BottomNavigationBackground,
    BottomNavigationLabelPosition,
};
pub use coach_indicator::CoachIndicatorState;
pub use color_control::ColorControlState;
pub use field::FieldState;
pub use floating_action_button::FloatingActionButtonState;
pub use form_item::FormItemState;
pub use in_field_progress_circle::InFieldProgressCircleState;
pub use opacity_checkerboard::{CheckerSize, OpacityCheckerboardState};
pub use scroll_zoom_bar::{
    ScrollZoomBar, ScrollZoomBarAction, ScrollZoomBarOptions, ScrollZoomBarPart, ScrollZoomBarSize,
    ScrollZoomBarState,
};
pub use stack_item::{
    StackItem, StackItemAction, StackItemSelectionStyle, StackItemState, StackItemVisual,
};
pub use standard_panel::{
    StandardPanel, StandardPanelAction, StandardPanelDensity, StandardPanelState,
    StandardPanelStyle, StandardPanelType,
};
pub use takeover_dialog::{
    TakeoverDialog, TakeoverDialogAction, TakeoverDialogState, TakeoverDialogVariant,
};

/// SDD 生成型 (Options / Part / Size / Variant 等)。State の `options` field 型を名指しできるよう全て再輸出する。
pub use contixion_design_data::components::{
    AccordionDensity, AccordionOptions, AccordionSize, ActionBarOptions, ActionBarPart,
    ActionButtonOptions, ActionButtonPart, ActionButtonSize, ActionGroupDensity,
    ActionGroupOptions, ActionGroupOrientation, ActionGroupOverflowMode, ActionGroupPart,
    ActionGroupSize, AlertBannerOptions, AlertBannerPart, AlertDialogOptions, AlertDialogPart,
    AvatarGroupPart, AvatarOptions, BadgeOptions, BadgePart, BadgeSize, BadgeStyle,
    BarPanelOptions, BarPanelPart, BodyPart, BreadcrumbsOptions, BreadcrumbsSeparator,
    ButtonGroupOptions, ButtonGroupOrientation, ButtonGroupPart, ButtonGroupSize, ButtonOptions,
    ButtonPart, ButtonSize, ButtonStyle, CalendarOptions, CalendarPart, CalendarSelectionMode,
    CalendarVisibleMonths, CardOptions, CardPart, CardVariant, CheckboxGroupLabelPosition,
    CheckboxGroupOptions, CheckboxGroupOrientation, CheckboxOptions, CheckboxSize,
    CloseButtonOptions, CloseButtonPart, CloseButtonSize, CloseButtonStaticColor, CoachMarkOptions,
    CoachMarkPart, CodePart, ColorAreaOptions, ColorAreaPart, ColorHandleOptions, ColorHandlePart,
    ColorLoupeOptions, ColorLoupePart, ColorSliderChannel, ColorSliderColorSpace,
    ColorSliderOptions, ColorSliderOrientation, ColorSliderPart, ColorWheelOptions, ColorWheelPart,
    ComboBoxMenuTrigger, ComboBoxOptions, ContextualHelpIcon, ContextualHelpOptions,
    ContextualHelpPart, DateFieldGranularity, DateFieldOptions, DatePickerGranularity,
    DatePickerLabelPosition, DatePickerOptions, DatePickerSelectionMode, DetailPart,
    DividerOptions, DividerPart, DividerSize, DividerStaticColor, DropZoneOptions, DropZonePart,
    FieldLabelLabelPosition, FieldLabelNecessityIndicator, FieldLabelOptions, FieldLabelSize,
    FieldLabelStaticColor, HeadingPart, HelpTextOptions, IllustratedMessagePart,
    InFieldButtonOptions, InFieldButtonPart, InFieldProgressCirclePart, InLineAlertPart,
    LinkOptions, LinkPart, LinkStaticColor, ListViewOptions, MenuOptions, MenuSelectionMode,
    MeterOptions, MeterPart, MeterSize, NumberFieldLabelPosition, NumberFieldNecessityIndicator,
    NumberFieldOptions, NumberFieldSize, PickerOptions, PopoverOptions, ProgressBarOptions,
    ProgressBarPart, ProgressBarSize, ProgressBarStaticColor, ProgressCircleOptions,
    ProgressCirclePart, ProgressCircleSize, ProgressCircleStaticColor, RadioButtonOptions,
    RadioButtonSize, RadioGroupLabelPosition, RadioGroupOptions, RadioGroupOrientation,
    RatingOptions, RatingSize, SearchFieldOptions, SearchFieldSize, SegmentedControlAlignment,
    SegmentedControlKeyboardActivation, SegmentedControlOptions, SegmentedControlOrientation,
    SelectBoxOptions, SelectBoxOrientation, SelectBoxPart, SideNavigationOptions,
    SideNavigationSelectionMode, SliderHandleStyle, SliderLabelPosition, SliderOptions,
    SliderOrientation, SliderSize, SliderTrackStyle, StackItemOptions, StackItemPart,
    StandardDialogOptions, StandardDialogPart, StandardPanelOptions, StandardPanelPart,
    StatusLightOptions, StatusLightPart, StatusLightSize, SwatchCornerRounding,
    SwatchGroupCornerRadius, SwatchGroupDensity, SwatchGroupOptions, SwatchGroupPart,
    SwatchGroupSelectionMode, SwatchGroupSize, SwatchOptions, SwatchPart, SwatchShape, SwatchSize,
    SwitchOptions, SwitchSize, TableOptions, TableSize, TableSortDirection, TabsDensity,
    TabsKeyboardActivation, TabsOptions, TabsOrientation, TabsSize, TagFieldOptions, TagGroupPart,
    TagOptions, TagSize, TakeoverDialogOptions, TakeoverDialogPart, TextAreaLabelPosition,
    TextAreaOptions, TextFieldInputType, TextFieldLabelPosition, TextFieldNecessityIndicator,
    TextFieldOptions, TextFieldSize, ThumbnailOptions, ThumbnailSize, TimeFieldGranularity,
    TimeFieldOptions, TitlePart, ToastOptions, ToastVariant, TooltipOptions, TooltipVariant,
    TrayOptions, TreeViewOptions,
};
