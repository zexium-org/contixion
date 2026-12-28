macro_rules! assert_close {
    ($left:expr, $right:expr) => {{
        let (left, right) = (f64::from($left), f64::from($right));
        assert!((left - right).abs() < 1e-4, "{left} != {right}");
    }};
}

macro_rules! assert_array_close {
    ($left:expr, $right:expr) => {{
        let (left, right) = ($left, $right);
        assert!(
            left.iter()
                .zip(right)
                .all(|(a, b)| (f64::from(*a) - f64::from(b)).abs() < 1e-4),
            "{left:?} != {right:?}"
        );
    }};
}

type TestResult = Result<(), Box<dyn std::error::Error>>;
type Laid = (contixion_layout::Tree, Vec<contixion_layout::LayoutRect>);

use contixion_core::Reducer;
use contixion_input::TextInputAction;
use contixion_widgets::tokens::{Scale, Theme};
use contixion_widgets::{
    Accordion, AccordionAction, AccordionItem, AccordionState, ActionButton, ActionButtonAction,
    ActionButtonState, Avatar, AvatarAction, AvatarSize, AvatarState, BadgeState, BadgeVariant,
    BreadcrumbItem, Breadcrumbs, BreadcrumbsAction, BreadcrumbsState, Button, ButtonAction,
    ButtonState, ButtonTreatment, Card, CardAction, CardState, Checkbox, CheckboxAction,
    CheckboxState, ColorArea, ColorAreaAction, ColorAreaState, ColorSlider, ColorSliderAction,
    ColorSliderState, ColorWheel, ColorWheelAction, ColorWheelState, Combobox, ComboboxAction,
    ComboboxState, Dialog, DialogAction, DialogState, DividerOrientation, DividerState, FieldLabel,
    FieldLabelAction, FieldLabelState, HelpText, HelpTextAction, HelpTextState, HelpTextVariant,
    IconName, Link, LinkAction, LinkState, Menu, MenuAction, MenuState, NumberField,
    NumberFieldAction, NumberFieldState, Picker, PickerAction, PickerState, Popover, PopoverAction,
    PopoverState, ProgressBar, ProgressBarAction, ProgressBarState, ProgressCircle,
    ProgressCircleAction, ProgressCircleState, Radio, RadioAction, RadioState, RangeHandle,
    RangeSlider, RangeSliderAction, RangeSliderState, Search, SearchAction, SearchState, Sidenav,
    SidenavAction, SidenavItem, SidenavState, Size, Slider, SliderAction, SliderState,
    StatusLightState, StatusLightVariant, Swatch, SwatchAction, SwatchGroup, SwatchGroupAction,
    SwatchGroupItem, SwatchGroupState, SwatchState, Switch, SwitchAction, SwitchState, TabItem,
    Table, TableAction, TableState, Tabs, TabsAction, TabsState, TextField, TextFieldAction,
    TextFieldState, Toast, ToastAction, ToastState, Tooltip, TooltipAction, TooltipState, Tray,
    TrayAction, TrayState,
};
use contixion_widgets_extras::{
    ColorField, ColorFieldAction, ColorFieldState, IconState, Overlay, OverlayAction, OverlayState,
    SplitView, SplitViewAction, SplitViewState, TopNav, TopNavAction, TopNavItem, TopNavState,
};

fn layout_of(view: &contixion_widgets::View) -> Result<Laid, contixion_layout::TreeError> {
    let measure = |run: &contixion_widgets::TextRun| {
        [
            f32::from(u16::try_from(run.text.chars().count()).unwrap_or(0)) * 8.0,
            16.0,
        ]
    };
    let tree = view.build(&measure)?.tree;
    let layout = contixion_layout::compute(&tree, [800.0, 600.0]);
    Ok((tree, layout.rects))
}

#[path = "widgets/collections.rs"]
mod collections;
#[path = "widgets/controls.rs"]
mod controls;
#[path = "widgets/overlays.rs"]
mod overlays;
