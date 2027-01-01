//! カラー部品・レイアウト・オーバーレイ基盤の見本カード (slice4)。
//! 状態を持たない表示専用スロットで、実寸の縮小ビューポートに描く。

use super::*;
use contixion::widgets::{
    BarPanelDensity, BarPanelOrientation, BarPanelState, BarPanelStyle,
    BottomNavigationAndroidItem, BottomNavigationAndroidOptions, BottomNavigationAndroidState,
    BottomNavigationBackground, BottomNavigationLabelPosition, CheckerSize, ColorControlState,
    ColorHandleState, ColorLoupeState, FloatingActionButtonState, ModalKind, ModalState,
    OpacityCheckerboardState, OverlayLayer, OverlayStackState, ScrollZoomBarOptions,
    ScrollZoomBarSize, ScrollZoomBarState, StandardPanelDensity, StandardPanelState,
    StandardPanelStyle, StandardPanelType, TakeoverDialogState, TakeoverDialogVariant,
    UnderlayState,
};

fn column(views: Vec<View>) -> View {
    View::column().gap(12.0).with_all(views)
}

fn row(views: Vec<View>) -> View {
    View::row().gap(16.0).align_center().with_all(views)
}

impl GalleryApp<'_> {
    fn fv(&self, state: &impl FoundationView) -> View {
        state.foundation_view(self.theme, self.scale)
    }

    fn panel(&self, width: f32, height: f32, label: &str) -> View {
        View::column()
            .size(width, height)
            .pad_all(16.0)
            .gap(8.0)
            .radius(8.0)
            .fill(view::gray(100, self.theme, self.scale))
            .border(1.0, view::gray(300, self.theme, self.scale))
            .with(self.body(label))
    }

    /// 最終 13 件: カラー部品 4、レイアウト 5、オーバーレイ基盤 4。
    pub(super) fn stage_foundation_items(&self) -> Vec<StageItem> {
        let colors = [
            [0.85, 0.15, 0.25, 1.0],
            [0.15, 0.45, 0.95, 1.0],
            [0.1, 0.75, 0.4, 0.65],
        ];
        let controls = row(colors
            .into_iter()
            .map(|color| self.fv(&ColorControlState::new(color)))
            .collect());
        let handles = row(vec![
            self.fv(&ColorHandleState::new(colors[0])),
            self.fv(&ColorHandleState::new(colors[1]).with_fill(false)),
            self.fv(&ColorHandleState::new(colors[2]).with_disabled(true)),
        ]);
        let loupes = row(vec![
            self.fv(&ColorLoupeState::new(colors[1]).with_open(true)),
            self.fv(&ColorLoupeState::new(colors[0])),
        ]);
        let checkerboards = row(vec![
            self.fv(&OpacityCheckerboardState::new(CheckerSize::Small, 8, 4)),
            self.fv(&OpacityCheckerboardState::new(CheckerSize::Large, 6, 3)),
        ]);

        let bar_panels = column(vec![
            self.fv(&BarPanelState::new()
                .with_orientation(BarPanelOrientation::Horizontal)
                .with_style(BarPanelStyle::Primary)
                .with_density(BarPanelDensity::Compact)
                .with_floating(true)
                .with_action(ActionButtonState::new().with_label("Cut"))
                .with_action(ActionButtonState::new().with_label("Copy"))
                .with_action(ActionButtonState::new().with_label("Paste"))),
            self.fv(&BarPanelState::new()
                .with_style(BarPanelStyle::Secondary)
                .with_density(BarPanelDensity::Spacious)
                .with_action(ActionButtonState::new().with_label("A"))
                .with_action(ActionButtonState::new().with_label("B"))),
        ]);
        let standard_panels = row(vec![
            StandardPanelState::new("Anchored")
                .with_density(StandardPanelDensity::Compact)
                .with_style(StandardPanelStyle::Primary)
                .view_with(self.theme, self.scale, self.body("Panel content"))
                .width(150.0),
            StandardPanelState::new("Floating")
                .with_density(StandardPanelDensity::Spacious)
                .with_style(StandardPanelStyle::Secondary)
                .with_placement(StandardPanelType::Floating)
                .view_with(self.theme, self.scale, self.body("Panel content"))
                .width(150.0),
        ]);
        let mut bottom_nav = BottomNavigationAndroidState::new()
            .with_options(BottomNavigationAndroidOptions {
                label_position: BottomNavigationLabelPosition::Bottom,
                background: BottomNavigationBackground::Primary,
            })
            .with_destination(IconName::Settings, "Home")
            .with_item(BottomNavigationAndroidItem::new(IconName::Copy, "Files").with_badge(true))
            .with_item(
                BottomNavigationAndroidItem::new(IconName::Paste, "Archive").with_disabled(true),
            );
        bottom_nav.select(1);
        let bottom_navigation = column(vec![
            self.fv(&bottom_nav).width(320.0),
            self.fv(&BottomNavigationAndroidState::new()
                .with_options(BottomNavigationAndroidOptions {
                    label_position: BottomNavigationLabelPosition::Side,
                    background: BottomNavigationBackground::Secondary,
                })
                .with_destination(IconName::Settings, "Home")
                .with_destination(IconName::Copy, "Files"))
                .width(320.0),
        ]);
        let fabs = row(vec![
            self.fv(&FloatingActionButtonState::new(
                IconName::Settings,
                "Create",
            )),
            self.fv(&FloatingActionButtonState::new(IconName::Copy, "Duplicate")),
        ]);
        let mut zoom = ScrollZoomBarState::new().with_options(ScrollZoomBarOptions {
            size: ScrollZoomBarSize::M,
            orientation: ScrollAxis::Horizontal,
            hide_track: false,
            hide_handles: false,
            scale_down: false,
            is_detached: false,
        });
        zoom.set_extent(0.35);
        zoom.set_position(0.25);
        let mut zoom_vertical = ScrollZoomBarState::new().with_options(ScrollZoomBarOptions {
            size: ScrollZoomBarSize::L,
            orientation: ScrollAxis::Vertical,
            hide_track: false,
            hide_handles: true,
            scale_down: true,
            is_detached: true,
        });
        zoom_vertical.set_extent(0.5);
        zoom_vertical.set_position(0.2);
        let zoom_bars = row(vec![
            zoom.view(240.0, self.theme, self.scale),
            zoom_vertical.view(120.0, self.theme, self.scale),
        ]);

        let modal = ModalState::new(ModalKind::Default)
            .with_open(true)
            .view_with(
                self.theme,
                self.scale,
                [320.0, 180.0],
                [190.0, 90.0],
                self.panel(190.0, 90.0, "Modal content"),
            );
        let underlay = View::boxed()
            .size(320.0, 140.0)
            .with(self.panel(320.0, 140.0, "Content behind underlay"))
            .with(UnderlayState::new().with_open(true).view(
                self.theme,
                self.scale,
                [320.0, 140.0],
            ));
        let stack = OverlayStackState::new().with_layers([
            OverlayLayer {
                id: 1,
                modal: false,
            },
            OverlayLayer { id: 2, modal: true },
            OverlayLayer {
                id: 3,
                modal: false,
            },
        ]);
        let overlay_stack = column(
            stack
                .layers()
                .iter()
                .enumerate()
                .map(|(index, layer)| {
                    View::row()
                        .size(300.0 - usize_f32(index) * 28.0, 42.0)
                        .pad_x(12.0)
                        .align_center()
                        .radius(6.0)
                        .fill(view::gray([200, 300, 400][index], self.theme, self.scale))
                        .border(1.0, view::gray(500, self.theme, self.scale))
                        .with(self.body(&format!(
                            "Layer {} (id {}, modal: {})",
                            index + 1,
                            layer.id,
                            layer.modal
                        )))
                })
                .collect(),
        );
        let takeover = TakeoverDialogState::new("Takeover dialog")
            .with_variant(TakeoverDialogVariant::FullScreen)
            .with_description("Fullscreen dialog content.")
            .with_primary("Confirm")
            .with_secondary("Secondary")
            .with_cancel("Cancel")
            .with_open(true)
            .view(self.theme, self.scale, [320.0, 220.0]);

        catalog!(
            self;
            ColorControl, "Group", @view controls => ("{}", "selection points");
            ColorHandle, "Group", @view handles => ("{}", "filled / unfilled / disabled");
            ColorLoupe, "Group", @view loupes => ("{}", "open / closed");
            OpacityCheckerboard, "Image", @view checkerboards => ("{}", "small / large squares");
            BarPanel, "Toolbar", @view bar_panels => ("{}", "horizontal floating / vertical");
            StandardPanel, "Group", @view standard_panels => ("{}", "anchored / floating");
            BottomNavigationAndroid, "TabList", @view bottom_navigation => ("selected: {}", bottom_nav.selected());
            FloatingActionButton, "Button", @view fabs => ("{}", "primary actions");
            ScrollZoomBar, "ScrollBar", @view zoom_bars => ("extent: {:.0}%, position: {:.0}%", zoom.extent() * 100.0, zoom.position() * 100.0);
            Modal, "Dialog", @view modal => ("{}", "underlay + centered content");
            Underlay, "Group", @view underlay => ("{}", "translucent screen cover");
            OverlayStack, "Group", @view overlay_stack => ("frontmost id: {:?}", stack.frontmost().map(|layer| layer.id));
            TakeoverDialog, "Dialog", @view takeover => ("{}", "fullscreen, scaled viewport");
        )
    }
}

/// `view(theme, scale)` を持つ状態の共通化。
trait FoundationView {
    fn foundation_view(&self, theme: Theme, scale: Scale) -> View;
}

macro_rules! foundation_view {
    ($($state:ty),+ $(,)?) => {$(
        impl FoundationView for $state {
            fn foundation_view(&self, theme: Theme, scale: Scale) -> View {
                self.view(theme, scale)
            }
        }
    )+};
}

foundation_view!(
    ColorControlState,
    ColorHandleState,
    ColorLoupeState,
    OpacityCheckerboardState,
    BarPanelState,
    BottomNavigationAndroidState,
    FloatingActionButtonState,
);
