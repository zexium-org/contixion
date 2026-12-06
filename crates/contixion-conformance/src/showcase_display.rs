//! 「表示」の 12 部品の `Showcase` と `Stepper`。

use contixion_core::Reducer;
use contixion_widgets::tokens::{Scale, Theme};
use contixion_widgets::{
    AvatarGroup, AvatarGroupAction, AvatarGroupState, BodyState, CardAction, CardHorizontal,
    CardHorizontalAction, CardHorizontalState, CardState, CodeState, CollectionCard,
    CollectionCardAction, CollectionCardState, DetailState, HeadingState, InLineAlertStyle,
    InLineAlertVariant, InlineAlert, InlineAlertAction, InlineAlertState, Steplist, SteplistAction,
    SteplistState, TagGroup, TagGroupAction, TagGroupState, TagsAction, TitleState, UserCard,
    UserCardAction, UserCardState, View,
};

use crate::behavior::call;
use crate::schema::AppearanceTest;
use crate::showcase::{Showcase, Stepper, scenario_from_stepper};

fn index_arg(args: &str) -> Option<usize> {
    args.trim().parse().ok()
}

fn flag_arg(args: &str) -> Option<bool> {
    args.trim().parse().ok()
}

/// 操作: `SetSelected(真偽)`, `ToggleSelected`, `SetLoading(真偽)`。
fn card_action(step: &str) -> Option<CardAction> {
    let (name, args) = call(step)?;
    match name {
        "SetSelected" => flag_arg(args).map(CardAction::SetSelected),
        "ToggleSelected" => Some(CardAction::ToggleSelected),
        "SetLoading" => flag_arg(args).map(CardAction::SetLoading),
        _ => None,
    }
}

fn card_observed(card: &CardState) -> Vec<String> {
    vec![
        format!("selected={}", card.selected),
        format!("loading={}", card.loading),
    ]
}

impl Showcase for InlineAlertState {
    const COMPONENT: &'static str = "InlineAlert";

    fn view(app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        let variant = match app.variant.as_str() {
            "informative" => InLineAlertVariant::Informative,
            "positive" => InLineAlertVariant::Positive,
            "notice" => InLineAlertVariant::Notice,
            "negative" => InLineAlertVariant::Negative,
            "accent" => InLineAlertVariant::Accent,
            _ => InLineAlertVariant::Neutral,
        };
        let style = match app.treatment.as_str() {
            "subtle" => InLineAlertStyle::Subtle,
            "bold" => InLineAlertStyle::Bold,
            _ => InLineAlertStyle::Outline,
        };
        Self::new("Alert text")
            .with_heading("Alert heading")
            .with_variant(variant)
            .with_style(style)
            .view(theme, scale)
    }
}

impl Stepper for InlineAlertState {
    const COMPONENT: &'static str = "InlineAlert";

    fn initial() -> Self {
        Self::new("Alert text")
    }

    fn apply(&mut self, step: &str) -> Option<()> {
        let action = match step {
            "Show" => InlineAlertAction::Show,
            "Dismiss" => InlineAlertAction::Dismiss,
            _ => return None,
        };
        InlineAlert.reduce(self, action);
        Some(())
    }

    fn observe(&self) -> Vec<String> {
        vec![format!("dismissed={}", self.is_dismissed())]
    }
}

impl Showcase for AvatarGroupState {
    const COMPONENT: &'static str = "AvatarGroup";

    fn view(_app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        Self::new()
            .with_avatar("a")
            .with_avatar("b")
            .with_avatar("c")
            .view(theme, scale)
    }
}

impl Stepper for AvatarGroupState {
    const COMPONENT: &'static str = "AvatarGroup";

    fn initial() -> Self {
        Self::new()
            .with_avatar("a")
            .with_avatar("b")
            .with_avatar("c")
    }

    /// 操作: `SetFocused(i)`, `ClearFocus`, `FocusNext`, `FocusPrevious`, `Remove(i)`。
    fn apply(&mut self, step: &str) -> Option<()> {
        let (name, args) = call(step)?;
        let action = match name {
            "SetFocused" => AvatarGroupAction::SetFocused(Some(index_arg(args)?)),
            "ClearFocus" => AvatarGroupAction::SetFocused(None),
            "FocusNext" => AvatarGroupAction::FocusNext,
            "FocusPrevious" => AvatarGroupAction::FocusPrevious,
            "Remove" => AvatarGroupAction::Remove(index_arg(args)?),
            _ => return None,
        };
        AvatarGroup.reduce(self, action);
        Some(())
    }

    fn observe(&self) -> Vec<String> {
        vec![
            format!(
                "focused={}",
                self.focused()
                    .map_or_else(|| "none".to_owned(), |index| index.to_string())
            ),
            format!("len={}", self.avatars.len()),
        ]
    }
}

impl Showcase for UserCardState {
    const COMPONENT: &'static str = "UserCard";

    fn view(_app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        Self::new("Ada")
            .with_subtitle("Designer")
            .view(theme, scale)
    }
}

impl Stepper for UserCardState {
    const COMPONENT: &'static str = "UserCard";

    fn initial() -> Self {
        Self::new("Ada")
    }

    fn apply(&mut self, step: &str) -> Option<()> {
        UserCard.reduce(self, UserCardAction::Card(card_action(step)?));
        Some(())
    }

    fn observe(&self) -> Vec<String> {
        card_observed(&self.card)
    }
}

impl Showcase for CollectionCardState {
    const COMPONENT: &'static str = "CollectionCard";

    fn view(_app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        Self::new("Set")
            .with_item("a")
            .with_item("b")
            .view(theme, scale)
    }
}

impl Stepper for CollectionCardState {
    const COMPONENT: &'static str = "CollectionCard";

    fn initial() -> Self {
        Self::new("Set").with_item("a")
    }

    /// 操作: カードの操作、`Add(文字列)`, `Remove(i)`。
    fn apply(&mut self, step: &str) -> Option<()> {
        let action = if let Some(card) = card_action(step) {
            CollectionCardAction::Card(card)
        } else {
            let (name, args) = call(step)?;
            match name {
                "Add" => CollectionCardAction::Add(args.to_owned()),
                "Remove" => CollectionCardAction::Remove(index_arg(args)?),
                _ => return None,
            }
        };
        CollectionCard.reduce(self, action);
        Some(())
    }

    fn observe(&self) -> Vec<String> {
        let mut observed = card_observed(&self.card);
        observed.push(format!("items={}", self.items.join(",")));
        observed
    }
}

impl Showcase for CardHorizontalState {
    const COMPONENT: &'static str = "CardHorizontal";

    fn view(_app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        Self::new("Title")
            .with_subtitle("Subtitle")
            .view(theme, scale)
    }
}

impl Stepper for CardHorizontalState {
    const COMPONENT: &'static str = "CardHorizontal";

    fn initial() -> Self {
        Self::new("Title")
    }

    fn apply(&mut self, step: &str) -> Option<()> {
        CardHorizontal.reduce(self, CardHorizontalAction::Card(card_action(step)?));
        Some(())
    }

    fn observe(&self) -> Vec<String> {
        card_observed(&self.card)
    }
}

impl Showcase for TagGroupState {
    const COMPONENT: &'static str = "TagGroup";

    fn view(_app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        Self::new()
            .with_label("Tags")
            .with_tag("a")
            .with_tag("b")
            .view(theme, scale)
    }
}

impl Stepper for TagGroupState {
    const COMPONENT: &'static str = "TagGroup";

    fn initial() -> Self {
        Self::new().with_tag("a").with_tag("b")
    }

    /// 操作: `Remove(i)`。
    fn apply(&mut self, step: &str) -> Option<()> {
        let (name, args) = call(step)?;
        let action = match name {
            "Remove" => TagsAction::Remove(index_arg(args)?),
            _ => return None,
        };
        TagGroup.reduce(self, TagGroupAction::Tags(action));
        Some(())
    }

    fn observe(&self) -> Vec<String> {
        vec![format!("len={}", self.tags.items.len())]
    }
}

impl Showcase for SteplistState {
    const COMPONENT: &'static str = "Steplist";

    fn view(_app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
        Self::new()
            .with_step("a")
            .with_step("b")
            .with_step("c")
            .with_current(1)
            .view(theme, scale)
    }
}

impl Stepper for SteplistState {
    const COMPONENT: &'static str = "Steplist";

    fn initial() -> Self {
        Self::new().with_step("a").with_step("b").with_step("c")
    }

    /// 操作: `Select(i)`, `Advance`, `Back`, `SetDisabled(真偽)`。
    fn apply(&mut self, step: &str) -> Option<()> {
        let (name, args) = call(step)?;
        let action = match name {
            "Select" => SteplistAction::Select(index_arg(args)?),
            "Advance" => SteplistAction::Advance,
            "Back" => SteplistAction::Back,
            "SetDisabled" => SteplistAction::SetDisabled(flag_arg(args)?),
            _ => return None,
        };
        Steplist.reduce(self, action);
        Some(())
    }

    fn observe(&self) -> Vec<String> {
        vec![format!("current={}", self.current())]
    }
}

/// 文字だけの部品。標準内容は固定の 1 文。
macro_rules! typography_showcase {
    ($($ty:ty => ($name:literal, $text:literal)),+ $(,)?) => {
        $(
            impl Showcase for $ty {
                const COMPONENT: &'static str = $name;

                fn view(_app: &AppearanceTest, theme: Theme, scale: Scale) -> View {
                    Self::new($text).view(theme, scale)
                }
            }
        )+
    };
}

typography_showcase! {
    HeadingState => ("Heading", "Heading text"),
    BodyState => ("Body", "Body text"),
    TitleState => ("Title", "Title text"),
    CodeState => ("Code", "Code text"),
    DetailState => ("Detail", "Detail text"),
}

scenario_from_stepper!(
    InlineAlertState,
    AvatarGroupState,
    UserCardState,
    CollectionCardState,
    CardHorizontalState,
    TagGroupState,
    SteplistState,
);
