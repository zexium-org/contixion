//! 全コンポーネントを鳥瞰できるギャラリー例。レジストリ全 112 件をカテゴリ別に並べ、
//! 未掲載 TODO は 0 件。
//! `cargo run -p contixion --example gallery --features gpu,platform`

use contixion::app::Lap;
use contixion::editing::{Editing, Editor};
use contixion::host::{MenuLayers, Ui};
use contixion::num::{f32_usize, f64_f32, usize_f32};
use contixion::platform::{Input, Window, WindowConfig};
use contixion::shell::{Chrome, Parts, Shell, run};
use contixion::text::FontSystem;
use contixion::tokens::{Scale, Theme};
use contixion::virtual_list::{flatten_tree, reorder};
use contixion::widget::{Dispatch, DragEnd, PointerEvent, ScrollHost, WidgetId, Widgets};
use contixion::widgets::Palette;
use contixion::widgets::ScrollViewAction;
use contixion::widgets::view;
use contixion::widgets::{
    AccordionItem, AccordionState, ActionBarState, ActionButtonState, ActionGroupState,
    ActionMenuState, AlertBannerState, AlertBannerVariant, AlertDialogState, AlertDialogVariant,
    AssetKind, AssetState, AvatarGroupState, AvatarState, BadgeState, BodyEmphasis, BodySize,
    BodyState, BreadcrumbItem, BreadcrumbsState, ButtonGroupState, ButtonState,
    CardHorizontalState, CardState, CheckboxState, CloseButtonState, CoachIndicatorState,
    CoachmarkState, CodeSize, CodeState, CollectionCardState, ColorAreaState, ColorFieldState,
    ColorSliderState, ColorWheelState, ComboboxState, ContextMenuState, ContextualHelpState,
    ContextualHelpVariant, DetailSize, DetailState, DialogState, DividerState, DropzoneState,
    FILES, FieldLabelState, HeadingSize, HeadingState, HelpTextState, IconName, IconState,
    IllustratedMessageState, InLineAlertStyle, InLineAlertVariant, InlineAlertState,
    LevelMeterAction, LevelMeterState, LinkState, ListViewState, MenuBarState, MenuItemData,
    MenuState, MeterState, NotificationBadgeState, NotificationBadgeVariant, NumberFieldState,
    OverlayState, PickerState, PopoverState, ProgressBarState, ProgressCircleState, RadioState,
    RangeSliderState, ScrollAxes, ScrollAxis, ScrollBarState, ScrollViewState, SearchState,
    SelectionMode, SidenavItem, SidenavState, Size, SliderState, SplitViewState, StackItemState,
    StatusLightState, SteplistState, SteplistVariant, SwatchGroupItem, SwatchGroupState,
    SwatchState, SwitchState, TabItem, TableAction, TableState, TabsState, TextAreaState,
    TextFieldState, ThumbnailState, TitleSize, TitleState, ToastState, TooltipState, TopNavItem,
    TopNavState, TrayState, TreeViewAction, TreeViewState, UserCardState, View,
};
use contixion::widgets_core::MotionPreference;
use std::f32::consts::TAU;
use std::path::PathBuf;

/// `(スロット, 見出し, 説明, view)` の一覧を、`状態 => (説明の書式)` の宣言から作る。
/// `@view 式` は、`状態.view(テーマ, スケール)` 以外で view を作る項目。
macro_rules! catalog {
    ($app:ident; $($rest:tt)*) => {{
        let mut items: Vec<StageItem> = Vec::new();
        catalog!(@push $app, items; $($rest)*);
        items
    }};
    (@push $app:ident, $items:ident;) => {};
    (@push $app:ident, $items:ident; $slot:ident, $role:literal, @view $view:expr => ($($info:tt)*); $($rest:tt)*) => {
        $items.push((Slot::$slot, category_of_card(stringify!($slot)), stringify!($slot), $role, format!($($info)*), $view));
        catalog!(@push $app, $items; $($rest)*);
    };
    (@push $app:ident, $items:ident; $slot:ident, $role:literal, $state:expr => ($($info:tt)*); $($rest:tt)*) => {
        $items.push((Slot::$slot, category_of_card(stringify!($slot)), stringify!($slot), $role, format!($($info)*), $state.view($app.theme, $app.scale)));
        catalog!(@push $app, $items; $($rest)*);
    };
}

#[path = "gallery/app.rs"]
mod app;
#[path = "gallery/foundations.rs"]
mod foundations;
#[path = "gallery/inputs.rs"]
mod inputs;
#[path = "gallery/layout.rs"]
mod layout;
#[path = "gallery/registry.rs"]
mod registry;
#[path = "gallery/samples.rs"]
mod samples;
#[path = "gallery/sections.rs"]
mod sections;
#[path = "gallery/shell.rs"]
mod shell;
#[path = "gallery/showcase.rs"]
mod showcase;
#[path = "gallery/stage.rs"]
mod stage;
#[path = "gallery/stages.rs"]
mod stages;

#[cfg(test)]
#[path = "gallery/tests.rs"]
mod tests;

use app::*;
use inputs::InputSamples;
use layout::chip_x;
use registry::{Category, category_of_card, counts, matches, todo_names};
use samples::*;
use sections::*;
use stage::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = WindowConfig {
        title: "contixion - All Widgets Showcase Gallery".to_string(),
        size: [1080, 720],
        position: None,
    };
    let fonts = FontSystem::system()?;
    run(config, move |_| GalleryApp::new(fonts))?;
    Ok(())
}
