//! アクセシビリティテスト。ウィジェットの `Role` を仕様表と照合する。

use accesskit::Role;
use contixion_widgets::{
    AccordionState, ActionBarState, ActionButtonState, ActionGroupState, AvatarState, BadgeState,
    BreadcrumbsState, ButtonGroupState, ButtonState, CardState, CheckboxState, CloseButtonState,
    ColorAreaState, ColorSliderState, ColorWheelState, ComboboxState, DialogState, DividerState,
    DropzoneState, FieldLabelState, HelpTextState, IconName, LinkState, ListViewState, MenuState,
    MeterState, NumberFieldState, PickerState, PopoverState, ProgressBarState, ProgressCircleState,
    RadioState, RangeSliderState, ScrollAxes, ScrollAxis, ScrollBarState, ScrollViewState,
    SearchState, SelectBoxGroupState, SelectBoxMode, SelectionMode, SidenavState, SliderState,
    StatusLightState, SwatchGroupState, SwatchState, SwitchState, TableState, TabsState,
    TextFieldState, ToastState, TooltipState, TrayState, TreeViewState,
};
use contixion_widgets_extras::{
    ActionMenuState, AssetKind, AssetState, ColorFieldState, ContextMenuState, DisclosureState,
    IconState, LevelMeterState, MenuBarState, NotificationBadgeState, OverlayState, SplitViewState,
    TopNavState,
};

use contixion_widgets::{
    AlertBannerState, AlertDialogState, ContextualHelpState, InfieldButtonKind, InfieldButtonState,
    TagsState,
};
use contixion_widgets::{
    AvatarGroupState, BodyState, CardHorizontalState, CodeState, CollectionCardState, DetailState,
    HeadingState, InlineAlertState, SteplistState, TagGroupState, TitleState, UserCardState,
};
use contixion_widgets::{
    BarPanelState, BottomNavigationAndroidState, CheckerSize, CoachIndicatorState,
    ColorControlState, FieldState, FloatingActionButtonState, FormItemState,
    InFieldProgressCircleState, OpacityCheckerboardState, ScrollZoomBarState, StackItemState,
    StandardPanelState, TakeoverDialogState,
};
use contixion_widgets::{
    CalendarState, CheckboxGroupState, DateFieldState, DatePickerState, RadioGroupState,
    RatingState, SegmentedControlState, SelectBoxState, TagFieldState, TextAreaState,
    TimeFieldState,
};
use contixion_widgets_extras::{FieldGroupState, ModalState, UnderlayState};

use crate::schema::{AccessibilityFailure, Spec};

/// ウィジェットの実際の `accesskit::Role` を取得する。
#[must_use]
pub fn widget_actual_role(component: &str) -> Role {
    match component {
        "Button" => ButtonState::new("Test").accesskit_role(),
        "ActionButton" => ActionButtonState::new().accesskit_role(),
        "ActionGroup" | "ActionButtonGroup" => ActionGroupState::action_button_group().role(),
        "ToggleButtonGroup" => ActionGroupState::toggle_button_group().role(),
        "ButtonGroup" => ButtonGroupState::new().role(),
        "ActionBar" => ActionBarState::new().role(),
        "CloseButton" => CloseButtonState::new().role(),
        "Icon" | "IconsWorkflow" => IconState::new(IconName::Add)
            .with_label("Label")
            .accesskit_role(),
        "Divider" => DividerState::new().accesskit_role(),
        "Link" => LinkState::new("Test", "/").accesskit_role(),
        "StatusLight" => StatusLightState::new("Test").accesskit_role(),
        "Badge" => BadgeState::new("Test").accesskit_role(),
        "ProgressBar" => ProgressBarState::new().accesskit_role(),
        "ProgressCircle" => ProgressCircleState::new().accesskit_role(),
        "Checkbox" => CheckboxState::new("Test").role(),
        "Radio" => RadioState::new("Test").role(),
        "Switch" => SwitchState::new("Test").role(),
        "Slider" => SliderState::new("Test").role(),
        "RangeSlider" => RangeSliderState::new("Test", 0.0, 100.0).role(),
        "Meter" => MeterState::new().role(),
        "Dropzone" => DropzoneState::new("Test").role(),
        "LevelMeter" => LevelMeterState::new("Test").role(),
        "TextField" => TextFieldState::new("Test").role(),
        "ScrollView" => ScrollViewState::new(ScrollAxes::Both).role(),
        "ScrollBar" => ScrollBarState::new(ScrollAxis::Vertical).role(),
        "Search" => SearchState::new("Test").role(),
        "NumberField" => NumberFieldState::new(None).role(),
        "FieldLabel" => FieldLabelState::new("Test").role(),
        "HelpText" => HelpTextState::new("Test").role(),
        "Overlay" => OverlayState::new().role(),
        "Popover" => PopoverState::new().role(),
        "Tooltip" => TooltipState::new("Tip").role(),
        "Menu" => MenuState::new().role(),
        "ContextMenu" => ContextMenuState::new().role(),
        "ActionMenu" => ActionMenuState::new().role(),
        "MenuBar" => MenuBarState::new().role(),
        "Picker" => PickerState::new().role(),
        "Combobox" => ComboboxState::new().role(),
        "Dialog" => DialogState::new("Title").role(),
        "Toast" => ToastState::new("Msg").role(),
        "Tray" => TrayState::new().role(),
        "Accordion" => AccordionState::new().role(),
        "Avatar" => AvatarState::new().role(),
        "Breadcrumbs" => BreadcrumbsState::new().role(),
        "Card" => CardState::new("Test").role(),
        "Sidenav" => SidenavState::new().role(),
        "SplitView" => SplitViewState::new().role(),
        "Table" => TableState::new(0).role(),
        "ListView" => ListViewState::new(0, SelectionMode::None).role(),
        "TreeView" => TreeViewState::new(SelectionMode::None).role(),
        "Tabs" => TabsState::new().role(),
        "TopNav" => TopNavState::new().role(),
        "ColorArea" => ColorAreaState::new().role(),
        "ColorSlider" => ColorSliderState::new().role(),
        "ColorWheel" => ColorWheelState::new().role(),
        "ColorField" => ColorFieldState::new().role(),
        "Swatch" => SwatchState::new([0.0, 0.0, 0.0, 1.0]).role(),
        "SwatchGroup" => SwatchGroupState::new().role(),
        "AlertBanner" => AlertBannerState::new("Test").role(),
        "AlertDialog" => AlertDialogState::new("Title", "Description").role(),
        "Underlay" => UnderlayState::new().role(),
        "Modal" => ModalState::default().role(),
        "ContextualHelp" => ContextualHelpState::new("Title", "Body").role(),
        "FieldGroup" => FieldGroupState::new().role(),
        "Tags" => TagsState::new().role(),
        "ClearButton" => InfieldButtonState::clear().role(),
        "PickerButton" => InfieldButtonState::picker().role(),
        "Calendar" => CalendarState::new().role(),
        "SingleCalendar" => CalendarState::single().role(),
        "DoubleCalendar" => CalendarState::double().role(),
        "TripleCalendar" => CalendarState::triple().role(),
        "CheckboxGroup" => CheckboxGroupState::new().role(),
        "DateField" => DateFieldState::new().role(),
        "DatePicker" => DatePickerState::new().role(),
        "RadioGroup" => RadioGroupState::new().role(),
        "Rating" => RatingState::default().role(),
        "SegmentedControl" => SegmentedControlState::new().role(),
        "SelectBox" => SelectBoxState::new("Test").role(),
        "TagField" => TagFieldState::new().role(),
        "TextArea" => TextAreaState::default().role(),
        "TimeField" => TimeFieldState::new().role(),
        "InfieldButton" => InfieldButtonState::new(InfieldButtonKind::Icon(IconName::Add)).role(),
        "InlineAlert" => InlineAlertState::new("Test").role(),
        "AvatarGroup" => AvatarGroupState::new().role(),
        "UserCard" => UserCardState::new("Test").role(),
        "CollectionCard" => CollectionCardState::new("Test").role(),
        "CardHorizontal" => CardHorizontalState::new("Test").role(),
        "TagGroup" => TagGroupState::new().role(),
        "Steplist" => SteplistState::new().role(),
        "Heading" => HeadingState::new("Test").role(),
        "Body" => BodyState::new("Test").role(),
        "Title" => TitleState::new("Test").role(),
        "Code" => CodeState::new("Test").role(),
        "Detail" => DetailState::new("Test").role(),
        _ => dialog_panel_role(component),
    }
}

/// ダイアログ・パネル系の `accesskit::Role`。未登録は `Role::Unknown`。
fn dialog_panel_role(component: &str) -> Role {
    match component {
        "TakeoverDialog" => TakeoverDialogState::new("Test").role(),
        "StandardPanel" => StandardPanelState::new("Test").role(),
        "BarPanel" => BarPanelState::new().role(),
        "StackItem" => StackItemState::new("Test").role(),
        _ => misc_role(component),
    }
}

/// 「その他」・M9 第 2 弾部品の `accesskit::Role`。未登録は `Role::Unknown`。
fn misc_role(component: &str) -> Role {
    match component {
        "FloatingActionButton" => FloatingActionButtonState::new(IconName::Add, "Add").role(),
        "BottomNavigationAndroid" => BottomNavigationAndroidState::new().role(),
        "CoachIndicator" => CoachIndicatorState::new().role(),
        "ColorControl" => ColorControlState::new([0.0, 0.0, 0.0, 1.0]).role(),
        "Field" => FieldState::new("Test").role(),
        "FormItem" => FormItemState::default().role(),
        "InFieldProgressCircle" => InFieldProgressCircleState::default().role(),
        "OpacityCheckerboard" => OpacityCheckerboardState::new(CheckerSize::Large, 1, 1).role(),
        "ScrollZoomBar" => ScrollZoomBarState::new().role(),
        "Asset" => AssetState::new("File", AssetKind::File).role(),
        "Disclosure" => DisclosureState::new("Title", "Content").role(),
        "NotificationBadge" => NotificationBadgeState::new(None).role(),
        "SelectBoxGroup" => SelectBoxGroupState::new(SelectBoxMode::Single).role(),
        _ => Role::Unknown,
    }
}

/// アクセシビリティテストを実行する。
#[must_use]
pub fn run_accessibility_tests(spec: &Spec) -> Vec<AccessibilityFailure> {
    let mut failures = Vec::new();

    let Some(a11y) = &spec.accessibility else {
        return failures;
    };

    let actual_role = widget_actual_role(&spec.meta.component);
    let actual_str = format!("{actual_role:?}");
    if actual_str != a11y.role {
        failures.push(AccessibilityFailure {
            expected_role: a11y.role.clone(),
            actual_role: actual_str,
        });
    }

    failures
}
