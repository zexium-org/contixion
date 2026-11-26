//! 「ダイアログ・パネル」の 4 部品の `Showcase` と `Stepper`。

use contixion_core::Reducer;
use contixion_widgets::tokens::{Scale, Theme};
use contixion_widgets::{
    ActionButtonState, BarPanelDensity, BarPanelOrientation, BarPanelState, BarPanelStyle,
    IconName, StackItem, StackItemAction, StackItemSelectionStyle, StackItemState, StandardPanel,
    StandardPanelAction, StandardPanelDensity, StandardPanelState, StandardPanelStyle,
    StandardPanelType, TakeoverDialog, TakeoverDialogAction, TakeoverDialogState,
    TakeoverDialogVariant, View,
};

use crate::behavior::call;
use crate::schema::AppearanceTest;
use crate::showcase::{Showcase, Stepper, scenario_from_stepper};

const VIEWPORT: [f32; 2] = [640.0, 400.0];

fn label(text: &str) -> View {
    View::text(text, 14.0, 400.0, [0.2, 0.2, 0.2, 1.0])
}

fn flag_arg(args: &str) -> Option<bool> {
    args.trim().parse().ok()
}

fn bar_actions(panel: BarPanelState) -> BarPanelState {
    ["Edit", "Delete"].into_iter().fold(panel, |panel, name| {
        panel.with_action(ActionButtonState::new().with_label(name))
    })
}

/// `variant = "full-screen"` で画面を満たす。それ以外は余白と覆いを持つ。
impl Showcase for TakeoverDialogState {
    const COMPONENT: &'static str = "TakeoverDialog";

    fn view(app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        let variant = if app.variant == "full-screen" {
            TakeoverDialogVariant::FullScreen
        } else {
            TakeoverDialogVariant::Dialog
        };
        Self::new("Dialog title")
            .with_description("Dialog description")
            .with_variant(variant)
            .with_primary("Done")
            .with_secondary("Save draft")
            .with_cancel("Cancel")
            .view_with(
                theme,
                scale,
                VIEWPORT,
                Some(label("Header")),
                vec![label("Dialog body")],
            )
    }
}

impl Stepper for TakeoverDialogState {
    const COMPONENT: &'static str = "TakeoverDialog";

    fn initial() -> Self {
        Self::new("Dialog title")
            .with_primary("Done")
            .with_secondary("Save draft")
            .with_cancel("Cancel")
    }

    /// 操作: `Open`, `Confirm`, `Secondary`, `Cancel`, `Dismiss`。
    fn apply(&mut self, step: &str) -> Option<()> {
        let action = match step {
            "Open" => TakeoverDialogAction::Open,
            "Confirm" => TakeoverDialogAction::Confirm,
            "Secondary" => TakeoverDialogAction::Secondary,
            "Cancel" => TakeoverDialogAction::Cancel,
            "Dismiss" => TakeoverDialogAction::Dismiss,
            _ => return None,
        };
        TakeoverDialog.reduce(self, action);
        Some(())
    }

    fn observe(&self) -> Vec<String> {
        vec![format!("open={}", self.is_open())]
    }
}

/// `size` は密度 (`s` は compact、`l` は spacious)、`variant = "secondary"` は副の背景、
/// `treatment` は `floating`・`dragged`、名前に `bare` を含むと、つかみ・閉じるボタン・区切りを隠す。
impl Showcase for StandardPanelState {
    const COMPONENT: &'static str = "StandardPanel";

    fn view(app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        let density = match app.size.as_str() {
            "s" => StandardPanelDensity::Compact,
            "l" => StandardPanelDensity::Spacious,
            _ => StandardPanelDensity::Regular,
        };
        let style = if app.variant == "secondary" {
            StandardPanelStyle::Secondary
        } else {
            StandardPanelStyle::Primary
        };
        let placement = match app.treatment.as_str() {
            "floating" => StandardPanelType::Floating,
            "dragged" => StandardPanelType::Dragged,
            _ => StandardPanelType::Anchored,
        };
        let panel = Self::new("Panel title")
            .with_density(density)
            .with_style(style)
            .with_placement(placement);
        let panel = if app.name.contains("bare") {
            panel
                .without_drag_handle()
                .without_close_button()
                .without_divider()
        } else {
            panel
        };
        panel.view_with(theme, scale, label("Panel content"))
    }
}

impl Stepper for StandardPanelState {
    const COMPONENT: &'static str = "StandardPanel";

    fn initial() -> Self {
        Self::new("Panel title")
    }

    /// 操作: `Open`, `Close`。
    fn apply(&mut self, step: &str) -> Option<()> {
        let action = match step {
            "Open" => StandardPanelAction::Open,
            "Close" => StandardPanelAction::Close,
            _ => return None,
        };
        StandardPanel.reduce(self, action);
        Some(())
    }

    fn observe(&self) -> Vec<String> {
        vec![format!("open={}", self.is_open())]
    }
}

/// `size` は密度 (`s` は compact、`l` は spacious、`xl` は extra-spacious)、`variant = "secondary"` は副の背景、
/// `treatment` に `horizontal`・`floating` を含めると、横並び・浮かせる。
impl Showcase for BarPanelState {
    const COMPONENT: &'static str = "BarPanel";

    fn view(app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        let density = match app.size.as_str() {
            "s" => BarPanelDensity::Compact,
            "l" => BarPanelDensity::Spacious,
            "xl" => BarPanelDensity::ExtraSpacious,
            _ => BarPanelDensity::Regular,
        };
        let style = if app.variant == "secondary" {
            BarPanelStyle::Secondary
        } else {
            BarPanelStyle::Primary
        };
        let orientation = if app.treatment.contains("horizontal") {
            BarPanelOrientation::Horizontal
        } else {
            BarPanelOrientation::Vertical
        };
        bar_actions(
            Self::new()
                .with_density(density)
                .with_style(style)
                .with_orientation(orientation)
                .with_floating(app.treatment.contains("floating")),
        )
        .view(theme, scale)
    }
}

/// `variant` は `icon`・`thumbnail`、`treatment = "checkbox"` は選択のチェックボックス、名前に `selected` を含むと選択済み。
impl Showcase for StackItemState {
    const COMPONENT: &'static str = "StackItem";

    fn view(app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        let item = Self::new("Item label")
            .with_description("Item description")
            .with_selected(app.name.contains("selected"))
            .with_action(ActionButtonState::new().with_icon(IconName::Add));
        let item = match app.variant.as_str() {
            "icon" => item.with_icon(IconName::Add),
            "thumbnail" => item.with_thumbnail(),
            _ => item,
        };
        let item = if app.treatment == "checkbox" {
            item.with_selection_style(StackItemSelectionStyle::Checkbox)
        } else {
            item
        };
        item.view(theme, scale)
    }
}

impl Stepper for StackItemState {
    const COMPONENT: &'static str = "StackItem";

    fn initial() -> Self {
        Self::new("Item label")
    }

    /// 操作: `SetSelected(真偽)`, `ToggleSelected`, `SetDisabled(真偽)`, `SetHovered(真偽)`,
    /// `SetFocused(真偽)`, `SetActive(真偽)`。
    fn apply(&mut self, step: &str) -> Option<()> {
        let (name, args) = call(step)?;
        let action = match name {
            "SetSelected" => StackItemAction::SetSelected(flag_arg(args)?),
            "ToggleSelected" => StackItemAction::ToggleSelected,
            "SetDisabled" => StackItemAction::SetDisabled(flag_arg(args)?),
            "SetHovered" => StackItemAction::SetHovered(flag_arg(args)?),
            "SetFocused" => StackItemAction::SetFocused(flag_arg(args)?),
            "SetActive" => StackItemAction::SetActive(flag_arg(args)?),
            _ => return None,
        };
        StackItem.reduce(self, action);
        Some(())
    }

    /// 操作の状態は実効値 (無効なら偽)。
    fn observe(&self) -> Vec<String> {
        let interaction = self.interaction();
        vec![
            format!("selected={}", self.is_selected),
            format!("disabled={}", self.is_disabled),
            format!("hovered={}", interaction.hovered),
            format!("focused={}", interaction.focused),
            format!("active={}", interaction.active),
        ]
    }
}

scenario_from_stepper!(TakeoverDialogState, StandardPanelState, StackItemState);
