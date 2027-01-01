//! フィードバック・案内とタイポグラフィ・コンテンツの見本カード (slice2)。
//! 状態を持たない表示専用スロットで、バリエーション行をその場で組み立てる。

use super::*;

fn column(views: Vec<View>) -> View {
    View::column().gap(8.0).with_all(views)
}

fn row(views: Vec<View>) -> View {
    View::row().gap(12.0).align_center().with_all(views)
}

impl GalleryApp<'_> {
    fn v(&self, state: &impl ViewOf) -> View {
        state.view_of(self.theme, self.scale)
    }

    /// フィードバック・案内 8 件。
    pub(super) fn stage_feedback_items(&self) -> Vec<StageItem> {
        let banners = column(
            [
                AlertBannerVariant::Neutral,
                AlertBannerVariant::Informative,
                AlertBannerVariant::Accent,
                AlertBannerVariant::Negative,
            ]
            .into_iter()
            .map(|variant| {
                self.v(&AlertBannerState::new("Banner message")
                    .with_variant(variant)
                    .with_dismissible(true)
                    .with_open(true))
                    .width(320.0)
            })
            .collect(),
        );
        let dialogs = column(vec![
            self.v(
                &AlertDialogState::new("Delete file?", "This cannot be undone.")
                    .with_variant(AlertDialogVariant::Destructive)
                    .with_confirm("Delete")
                    .with_cancel("Cancel")
                    .with_open(true),
            ),
            self.v(
                &AlertDialogState::new("Unsaved changes", "Save before leaving?")
                    .with_variant(AlertDialogVariant::Warning)
                    .with_confirm("Save")
                    .with_secondary("Discard")
                    .with_cancel("Cancel")
                    .with_open(true),
            ),
        ]);
        let inline = column(
            [
                InLineAlertVariant::Informative,
                InLineAlertVariant::Positive,
                InLineAlertVariant::Notice,
                InLineAlertVariant::Negative,
            ]
            .into_iter()
            .map(|variant| {
                self.v(&InlineAlertState::new("Inline alert description")
                    .with_variant(variant)
                    .with_heading("Heading"))
                    .width(320.0)
            })
            .chain([self
                .v(&InlineAlertState::new("Bold style with action")
                    .with_variant(InLineAlertVariant::Accent)
                    .with_style(InLineAlertStyle::Bold)
                    .with_action("Retry"))
                .width(320.0)])
            .collect(),
        );
        let help = row(vec![
            self.v(&ContextualHelpState::new("Help title", "Help body text.")
                .with_variant(ContextualHelpVariant::Help)
                .with_open(true)),
            self.v(&ContextualHelpState::new("Info", "Info body.")
                .with_variant(ContextualHelpVariant::Info)),
            self.v(&ContextualHelpState::new("Disabled", "").with_disabled(true)),
        ]);
        let coach = self.v(
            &CoachmarkState::new("New feature", "Try the new export flow.", 3)
                .with_action_label("Next"),
        );
        let indicator = row(vec![
            self.v(&CoachIndicatorState::new().with_expanded(true)),
            self.v(&CoachIndicatorState::new()),
        ]);
        let illustrated =
            IllustratedMessageState::new("No results", "Try a different search term.").view_with(
                self.theme,
                self.scale,
                view::disc(64.0, view::gray(300, self.theme, self.scale)),
            );
        let badges = row(vec![
            self.v(&NotificationBadgeState::new(None)),
            self.v(&NotificationBadgeState::new(Some(3))),
            self.v(&NotificationBadgeState::new(Some(120))
                .with_variant(NotificationBadgeVariant::Negative)),
            self.v(&NotificationBadgeState::new(Some(9))
                .with_variant(NotificationBadgeVariant::Informative)
                .with_size(Size::L)),
            self.v(&NotificationBadgeState::new(Some(1))
                .with_variant(NotificationBadgeVariant::Neutral)
                .with_size(Size::S)),
        ]);
        catalog!(
            self;
            AlertBanner, "Alert", @view banners => ("{}", "variants: neutral/informative/accent/negative, dismissible");
            AlertDialog, "AlertDialog", @view dialogs => ("{}", "variants: destructive/warning");
            InlineAlert, "Alert", @view inline => ("{}", "variants + bold style");
            ContextualHelp, "Button", @view help => ("{}", "help open / info / disabled");
            Coachmark, "Dialog", @view coach => ("{}", "step 1 of 3");
            CoachIndicator, "Button", @view indicator => ("{}", "expanded / collapsed");
            IllustratedMessage, "Group", @view illustrated => ("{}", "heading + description");
            NotificationBadge, "Status", @view badges => ("{}", "dot / count / max 99+ / sizes");
        )
    }

    /// タイポグラフィ・コンテンツ 13 件。
    pub(super) fn stage_content_items(&self) -> Vec<StageItem> {
        let body = column(vec![
            self.v(&BodyState::new("Body S").with_size(BodySize::S)),
            self.v(&BodyState::new("Body M (default)")),
            self.v(&BodyState::new("Body L").with_size(BodySize::L)),
            self.v(&BodyState::new("Body strong").with_emphasis(BodyEmphasis {
                emphasized: false,
                strong: true,
            })),
        ]);
        let heading = column(vec![
            self.v(&HeadingState::new("Heading S").with_size(HeadingSize::S)),
            self.v(&HeadingState::new("Heading M")),
            self.v(&HeadingState::new("Heading L").with_size(HeadingSize::L)),
        ]);
        let title = column(vec![
            self.v(&TitleState::new("Title S").with_size(TitleSize::S)),
            self.v(&TitleState::new("Title M")),
            self.v(&TitleState::new("Title L").with_size(TitleSize::L)),
        ]);
        let detail = column(vec![
            self.v(&DetailState::new("DETAIL S").with_size(DetailSize::S)),
            self.v(&DetailState::new("DETAIL M")),
            self.v(&DetailState::new("DETAIL L").with_size(DetailSize::L)),
        ]);
        let code = column(vec![
            self.v(&CodeState::new("code S").with_size(CodeSize::S)),
            self.v(&CodeState::new("code M")),
            self.v(&CodeState::new("code L").with_size(CodeSize::L)),
        ]);
        let thumbs = row(vec![
            self.v(&ThumbnailState::new("S", [0.2, 0.5, 0.9, 1.0]).with_size(Size::S)),
            self.v(&ThumbnailState::new("M", [0.9, 0.4, 0.2, 1.0])),
            self.v(&ThumbnailState::new("L", [0.2, 0.8, 0.4, 1.0]).with_size(Size::L)),
            self.v(&ThumbnailState::new("XL", [0.6, 0.3, 0.9, 1.0]).with_size(Size::XL)),
            self.v(&ThumbnailState::new("disabled", [0.5, 0.5, 0.5, 1.0]).with_disabled(true)),
        ]);
        let assets = row(vec![
            self.v(&AssetState::new("file.png", AssetKind::File)),
            self.v(&AssetState::new("folder", AssetKind::Folder)),
            self.v(&AssetState::new("selected", AssetKind::File).with_selected(true)),
        ]);
        let group = self.v(&AvatarGroupState::new()
            .with_label("Team members")
            .with_avatar("A")
            .with_avatar("B")
            .with_avatar("C")
            .with_avatar("D"));
        let user = self.v(&UserCardState::new("Ada Lovelace").with_subtitle("Engineer"));
        let horizontal = CardHorizontalState::new("Horizontal card")
            .with_subtitle("Subtitle text")
            .view_with(
                self.theme,
                self.scale,
                view::disc(48.0, view::gray(200, self.theme, self.scale)),
            );
        let collection = self.v(&CollectionCardState::new("Collection")
            .with_item("Item 1")
            .with_item("Item 2")
            .with_item("Item 3"));
        let steps = column(vec![
            self.v(&SteplistState::new()
                .with_step("Cart")
                .with_step("Shipping")
                .with_step("Payment")
                .with_current(1)),
            self.v(&SteplistState::new()
                .with_step("Done")
                .with_step("Current")
                .with_current(1)
                .with_variant(SteplistVariant::Emphasized)
                .with_size(Size::L)),
        ]);
        let stack = column(vec![
            self.v(&StackItemState::new("Stack item")
                .with_description("Description text")
                .with_action(ActionButtonState::new().with_label("Open"))),
            self.v(&StackItemState::new("Selected").with_selected(true)),
            self.v(&StackItemState::new("Disabled").with_disabled(true)),
        ]);
        catalog!(
            self;
            Body, "Paragraph", @view body => ("{}", "sizes S/M/L + strong");
            Heading, "Heading", @view heading => ("{}", "sizes S/M/L");
            Title, "Heading", @view title => ("{}", "sizes S/M/L");
            Detail, "Paragraph", @view detail => ("{}", "sizes S/M/L");
            Code, "Paragraph", @view code => ("{}", "sizes S/M/L");
            Thumbnail, "Image", @view thumbs => ("{}", "sizes S/M/L/XL + disabled");
            Asset, "Group", @view assets => ("{}", "file / folder / selected");
            AvatarGroup, "Group", @view group => ("{}", "4 avatars + label");
            UserCard, "Group", @view user => ("{}", "name + subtitle");
            CardHorizontal, "Group", @view horizontal => ("{}", "preview + title");
            CollectionCard, "Group", @view collection => ("{}", "3 items");
            Steplist, "List", @view steps => ("{}", "current 2/3, emphasized L");
            StackItem, "ListItem", @view stack => ("{}", "action / selected / disabled");
        )
    }
}

/// `view(theme, scale)` を持つ状態の共通化。
trait ViewOf {
    fn view_of(&self, theme: Theme, scale: Scale) -> View;
}

macro_rules! view_of {
    ($($state:ty),+ $(,)?) => {$(
        impl ViewOf for $state {
            fn view_of(&self, theme: Theme, scale: Scale) -> View {
                self.view(theme, scale)
            }
        }
    )+};
}

view_of!(
    AlertBannerState,
    AlertDialogState,
    InlineAlertState,
    ContextualHelpState,
    CoachmarkState,
    CoachIndicatorState,
    NotificationBadgeState,
    BodyState,
    HeadingState,
    TitleState,
    DetailState,
    CodeState,
    ThumbnailState,
    AssetState,
    AvatarGroupState,
    UserCardState,
    CollectionCardState,
    SteplistState,
    StackItemState,
);
