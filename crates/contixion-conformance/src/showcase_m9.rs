//! M9 第 2 弾 (未配線だった 4 部品: `Asset`, `Disclosure`, `NotificationBadge`, `SelectBoxGroup`) の
//! `Showcase` と `Stepper`。

use contixion_core::Reducer;
use contixion_widgets::tokens::{Scale, Theme};
use contixion_widgets::{
    SelectBoxGroup, SelectBoxGroupAction, SelectBoxGroupState, SelectBoxItem, SelectBoxMode, Size,
    View,
};
use contixion_widgets_extras::{
    Asset, AssetAction, AssetKind, AssetState, Disclosure, DisclosureAction, DisclosureState,
    NotificationBadge, NotificationBadgeAction, NotificationBadgeState, NotificationBadgeVariant,
};

use crate::behavior::call;
use crate::schema::AppearanceTest;
use crate::showcase::{Showcase, Stepper, scenario_from_stepper};

fn size_of(app: &AppearanceTest) -> Size {
    match app.size.as_str() {
        "s" => Size::S,
        "l" => Size::L,
        "xl" => Size::XL,
        _ => Size::M,
    }
}

fn flag_arg(args: &str) -> Option<bool> {
    args.trim().parse().ok()
}

fn usize_arg(args: &str) -> Option<usize> {
    args.trim().parse().ok()
}

fn u32_arg(args: &str) -> Option<u32> {
    args.trim().parse().ok()
}

impl Showcase for AssetState {
    const COMPONENT: &'static str = "Asset";

    fn view(app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        let (kind, label) = if app.variant == "folder" {
            (AssetKind::Folder, "Folder")
        } else {
            (AssetKind::File, "File")
        };
        Self::new(label, kind)
            .with_selected(app.treatment == "selected")
            .view(theme, scale)
    }
}

impl Stepper for AssetState {
    const COMPONENT: &'static str = "Asset";

    fn initial() -> Self {
        Self::new("Document.pdf", AssetKind::File)
    }

    fn apply(&mut self, step: &str) -> Option<()> {
        let action = if step == "Toggle" {
            AssetAction::Toggle
        } else if let Some(("SetSelected", args)) = call(step) {
            AssetAction::SetSelected(flag_arg(args)?)
        } else {
            return None;
        };
        Asset.reduce(self, action);
        Some(())
    }

    fn observe(&self) -> Vec<String> {
        vec![format!("selected={}", self.is_selected())]
    }
}

impl Showcase for DisclosureState {
    const COMPONENT: &'static str = "Disclosure";

    fn view(app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        Self::new("Details", "Hidden content")
            .with_size(size_of(app))
            .with_open(app.treatment == "open" || app.variant == "open")
            .view(theme, scale)
    }
}

impl Stepper for DisclosureState {
    const COMPONENT: &'static str = "Disclosure";

    fn initial() -> Self {
        Self::new("Details", "Content")
    }

    fn apply(&mut self, step: &str) -> Option<()> {
        let action = match step {
            "Toggle" => DisclosureAction::Toggle,
            "Open" => DisclosureAction::Open,
            "Close" => DisclosureAction::Close,
            _ => match call(step) {
                Some(("SetDisabled", args)) => DisclosureAction::SetDisabled(flag_arg(args)?),
                _ => return None,
            },
        };
        Disclosure.reduce(self, action);
        Some(())
    }

    fn observe(&self) -> Vec<String> {
        vec![
            format!("open={}", self.is_open()),
            format!("disabled={}", self.is_disabled()),
        ]
    }
}

impl Showcase for NotificationBadgeState {
    const COMPONENT: &'static str = "NotificationBadge";

    fn view(app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        let value = match app.treatment.as_str() {
            "count" => Some(5),
            "overflow" => Some(120),
            _ => None,
        };
        let variant = match app.variant.as_str() {
            "informative" => NotificationBadgeVariant::Informative,
            "neutral" => NotificationBadgeVariant::Neutral,
            "negative" => NotificationBadgeVariant::Negative,
            _ => NotificationBadgeVariant::Accent,
        };
        Self::new(value)
            .with_size(size_of(app))
            .with_variant(variant)
            .view(theme, scale)
    }
}

impl Stepper for NotificationBadgeState {
    const COMPONENT: &'static str = "NotificationBadge";

    fn initial() -> Self {
        Self::new(None)
    }

    fn apply(&mut self, step: &str) -> Option<()> {
        let action = if step == "Increment" {
            NotificationBadgeAction::Increment
        } else {
            let (name, args) = call(step)?;
            match name {
                "SetValue" if args.trim() == "None" => NotificationBadgeAction::SetValue(None),
                "SetValue" => NotificationBadgeAction::SetValue(Some(u32_arg(args)?)),
                "SetMax" => NotificationBadgeAction::SetMax(u32_arg(args)?),
                _ => return None,
            }
        };
        NotificationBadge.reduce(self, action);
        Some(())
    }

    fn observe(&self) -> Vec<String> {
        vec![format!("text={}", self.text().as_deref().unwrap_or("dot"))]
    }
}

impl Showcase for SelectBoxGroupState {
    const COMPONENT: &'static str = "SelectBoxGroup";

    fn view(app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        let mut state = Self::new(SelectBoxMode::Single)
            .with_item(SelectBoxItem::new("Option A").with_description("Detail A"))
            .with_item(SelectBoxItem::new("Option B").with_description("Detail B"));
        if app.treatment == "selected" {
            SelectBoxGroup.reduce(&mut state, SelectBoxGroupAction::Toggle(0));
        }
        state.view(theme, scale)
    }
}

impl Stepper for SelectBoxGroupState {
    const COMPONENT: &'static str = "SelectBoxGroup";

    fn initial() -> Self {
        Self::new(SelectBoxMode::Single)
            .with_item(SelectBoxItem::new("Option A"))
            .with_item(SelectBoxItem::new("Option B"))
    }

    fn apply(&mut self, step: &str) -> Option<()> {
        let action = if step == "Clear" {
            SelectBoxGroupAction::Clear
        } else {
            let (name, args) = call(step)?;
            match name {
                "Toggle" => SelectBoxGroupAction::Toggle(usize_arg(args)?),
                "SetDisabled" => SelectBoxGroupAction::SetDisabled(flag_arg(args)?),
                "SetMode" => match args.trim() {
                    "single" => SelectBoxGroupAction::SetMode(SelectBoxMode::Single),
                    "multiple" => SelectBoxGroupAction::SetMode(SelectBoxMode::Multiple),
                    _ => return None,
                },
                _ => return None,
            }
        };
        SelectBoxGroup.reduce(self, action);
        Some(())
    }

    fn observe(&self) -> Vec<String> {
        let selected = self
            .selected()
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join(",");
        let mode = match self.mode {
            SelectBoxMode::Single => "single",
            SelectBoxMode::Multiple => "multiple",
        };
        vec![
            format!("selected={selected}"),
            format!("mode={mode}"),
            format!("disabled={}", self.is_disabled()),
        ]
    }
}

scenario_from_stepper!(
    AssetState,
    DisclosureState,
    NotificationBadgeState,
    SelectBoxGroupState,
);
