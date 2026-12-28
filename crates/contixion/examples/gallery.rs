//! 全 42 ウィジェットを一覧・操作できるギャラリー例。
//! `cargo run -p contixion --example gallery --features gpu,platform`

use contixion::app::Lap;
use contixion::editing::{Editing, Editor};
use contixion::host::{MenuLayers, Ui};
use contixion::num::{f32_usize, f64_f32, u32_f32, usize_f32};
use contixion::platform::{Input, Key, Window, WindowConfig};
use contixion::pointer::equal_cell;
use contixion::shell::{Chrome, Parts, Shell, run};
use contixion::text::FontSystem;
use contixion::tokens::{Scale, Theme};
use contixion::virtual_list::{flatten_tree, reorder};
use contixion::widget::{Dispatch, DragEnd, PointerEvent, ScrollHost, Widgets};
use contixion::widgets::Palette;
use contixion::widgets::view;
use contixion::widgets::{
    AccordionItem, AccordionState, ActionBarState, ActionButtonState, ActionGroupState,
    ActionMenuState, AvatarState, BadgeState, BreadcrumbItem, BreadcrumbsState, ButtonGroupState,
    ButtonState, CardState, CheckboxState, CloseButtonState, ColorAreaState, ColorFieldState,
    ColorSliderState, ColorWheelState, ComboboxState, ContextMenuState, DialogState, DividerState,
    DropzoneState, FILES, FieldLabelState, HelpTextState, IconName, IconState, LevelMeterAction,
    LevelMeterState, LinkState, ListViewState, MenuBarState, MenuItemData, MenuState, MeterState,
    NumberFieldState, OverlayState, PickerState, PopoverState, ProgressBarState,
    ProgressCircleState, RadioState, RangeSliderState, ScrollAxes, ScrollAxis, ScrollBarState,
    ScrollViewState, SearchState, SelectionMode, SidenavItem, SidenavState, SliderState,
    SplitViewState, StatusLightState, SwatchGroupItem, SwatchGroupState, SwatchState, SwitchState,
    TabItem, TableAction, TableState, TabsState, TextFieldState, ToastState, TooltipState,
    TopNavItem, TopNavState, TrayState, TreeViewAction, TreeViewState, View,
};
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
        $items.push((Slot::$slot, $role, format!($($info)*), $view));
        catalog!(@push $app, $items; $($rest)*);
    };
    (@push $app:ident, $items:ident; $slot:ident, $role:literal, $state:expr => ($($info:tt)*); $($rest:tt)*) => {
        $items.push((Slot::$slot, $role, format!($($info)*), $state.view($app.theme, $app.scale)));
        catalog!(@push $app, $items; $($rest)*);
    };
}

#[path = "gallery/app.rs"]
mod app;
#[path = "gallery/samples.rs"]
mod samples;
#[path = "gallery/sections.rs"]
mod sections;
#[path = "gallery/shell.rs"]
mod shell;
#[path = "gallery/stage.rs"]
mod stage;
#[path = "gallery/stages.rs"]
mod stages;

#[cfg(test)]
#[path = "gallery/tests.rs"]
mod tests;

use app::*;
use samples::*;
use sections::*;
use stage::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = WindowConfig {
        title: "contixion - All Widgets Showcase Gallery".to_string(),
        size: [1080, 720],
    };
    let fonts = FontSystem::system()?;
    run(config, move |_| GalleryApp::new(fonts))?;
    Ok(())
}
