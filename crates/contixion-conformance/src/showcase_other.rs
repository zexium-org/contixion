//! 「その他」の 9 部品の `Showcase`。

use contixion_widgets::tokens::{Scale, Theme};
use contixion_widgets::{
    BottomNavigationAndroidState, CheckerSize, CoachIndicatorState, ColorControlState, FieldState,
    FloatingActionButtonState, FormItemState, IconName, InFieldProgressCircleState,
    OpacityCheckerboardState, ScrollZoomBarState, Size, View,
};

use crate::schema::AppearanceTest;
use crate::showcase::Showcase;

fn size_of(app: &AppearanceTest) -> Size {
    match app.size.as_str() {
        "s" => Size::S,
        "l" => Size::L,
        "xl" => Size::XL,
        _ => Size::M,
    }
}

fn body() -> View {
    View::row().size(160.0, 32.0)
}

impl Showcase for FloatingActionButtonState {
    const COMPONENT: &'static str = "FloatingActionButton";

    fn view(_: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        Self::new(IconName::Add, "Add").view(theme, scale)
    }
}

/// `treatment = "second"` で 2 番目の項目を選ぶ。
impl Showcase for BottomNavigationAndroidState {
    const COMPONENT: &'static str = "BottomNavigationAndroid";

    fn view(app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        let mut bar = [
            ("Home", IconName::Folder),
            ("Search", IconName::Search),
            ("Settings", IconName::Settings),
        ]
        .into_iter()
        .fold(Self::new(), |bar, (label, icon)| {
            bar.with_destination(icon, label)
        });
        if app.treatment == "second" {
            bar.select(1);
        }
        bar.view(theme, scale)
    }
}

/// `variant = "expanded"` で輪を描く。
impl Showcase for CoachIndicatorState {
    const COMPONENT: &'static str = "CoachIndicator";

    fn view(app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        Self::new()
            .expanded(app.variant == "expanded")
            .view(theme, scale)
    }
}

impl Showcase for ColorControlState {
    const COMPONENT: &'static str = "ColorControl";

    fn view(_: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        Self::new([0.9, 0.2, 0.2, 1.0]).view(theme, scale)
    }
}

/// `variant = "error"` で誤り、`treatment = "side"` でラベルを横に置く。
impl Showcase for FieldState {
    const COMPONENT: &'static str = "Field";

    fn view(app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        let field = Self::new("Field label")
            .with_size(size_of(app))
            .with_description("Help text");
        let field = if app.variant == "error" {
            field.with_error("Error text")
        } else {
            field
        };
        let field = if app.treatment == "side" {
            field.label_beside()
        } else {
            field
        };
        field.view(body(), theme, scale)
    }
}

impl Showcase for FormItemState {
    const COMPONENT: &'static str = "FormItem";

    fn view(app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        Self::new(
            FieldState::new("Item label")
                .with_size(size_of(app))
                .with_description("Help text"),
        )
        .view(body(), theme, scale)
    }
}

/// `variant = "determinate"` で半分の進捗を描く。
impl Showcase for InFieldProgressCircleState {
    const COMPONENT: &'static str = "InFieldProgressCircle";

    fn view(app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        let circle = Self::new(size_of(app));
        if app.variant == "determinate" {
            circle.with_value(0.5)
        } else {
            circle
        }
        .view(theme, scale)
    }
}

/// `size = "s"` で小さい升。
impl Showcase for OpacityCheckerboardState {
    const COMPONENT: &'static str = "OpacityCheckerboard";

    fn view(app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        let size = if app.size == "s" {
            CheckerSize::Small
        } else {
            CheckerSize::Large
        };
        Self::new(size, 4, 2).view(theme, scale)
    }
}

/// `variant = "zoomed"` で表示範囲を狭め、位置を中央へ寄せる。
impl Showcase for ScrollZoomBarState {
    const COMPONENT: &'static str = "ScrollZoomBar";

    fn view(app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        let mut bar = Self::new();
        if app.variant == "zoomed" {
            bar.set_extent(0.4);
            bar.set_position(0.3);
        }
        bar.view(200.0, theme, scale)
    }
}
