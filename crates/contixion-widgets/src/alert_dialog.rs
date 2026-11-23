//! `AlertDialog` ウィジェット (SDD 準拠)。`Dialog` の拡張で、確認・警告・破壊的操作の応答を求める。
//!
//! 寸法: 幅は `alert-dialog-minimum-width` 以上 `alert-dialog-maximum-width` 以下、
//! 見出しは `alert-dialog-title-font-size`、説明は `alert-dialog-description-font-size`。
//! ボタンは確認、副操作、取り消しの順に並ぶ。確認ボタンは `Destructive` と `Error` で否定色になる。

use std::ops::{Deref, DerefMut};

use accesskit::Role;
use contixion_core::{Effect, Reducer};
pub use contixion_design_data::components::AlertDialogVariant;
use contixion_design_data::components::{AlertDialogOptions, AlertDialogPart};
use contixion_icons::IconName;
use contixion_tokens::{Scale, Theme};

use crate::button::{ButtonState, ButtonTreatment, ButtonVariant};
use crate::common::token_length;
use crate::view::{self, View};

const fn variant_icon(variant: AlertDialogVariant) -> Option<IconName> {
    match variant {
        AlertDialogVariant::Warning => Some(IconName::AlertTriangle),
        AlertDialogVariant::Error => Some(IconName::AlertDiamond),
        AlertDialogVariant::Confirmation
        | AlertDialogVariant::Information
        | AlertDialogVariant::Destructive => None,
    }
}

const fn variant_confirm_button(variant: AlertDialogVariant) -> ButtonVariant {
    match variant {
        AlertDialogVariant::Error | AlertDialogVariant::Destructive => ButtonVariant::Negative,
        AlertDialogVariant::Confirmation
        | AlertDialogVariant::Information
        | AlertDialogVariant::Warning => ButtonVariant::Accent,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AlertDialogState {
    pub options: AlertDialogOptions,
    pub headline: String,
    pub description: String,
    pub variant: AlertDialogVariant,
    pub confirm_label: String,
    pub secondary_label: Option<String>,
    pub cancel_label: Option<String>,
    open: bool,
}

impl Deref for AlertDialogState {
    type Target = AlertDialogOptions;
    fn deref(&self) -> &Self::Target {
        &self.options
    }
}

impl DerefMut for AlertDialogState {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.options
    }
}

impl AlertDialogState {
    /// 開いた状態の確認ダイアログ。
    #[must_use]
    pub fn new(headline: impl Into<String>, description: impl Into<String>) -> Self {
        let hl = headline.into();
        let desc = description.into();
        let opts = AlertDialogOptions {
            title: Some(hl.clone()),
            description: Some(desc.clone()),
            primary_action_label: Some("Confirm".to_string()),
            variant: AlertDialogVariant::Confirmation,
            ..Default::default()
        };
        Self {
            options: opts,
            headline: hl,
            description: desc,
            variant: AlertDialogVariant::Confirmation,
            confirm_label: "Confirm".to_string(),
            secondary_label: None,
            cancel_label: None,
            open: true,
        }
    }

    #[must_use]
    pub const fn with_variant(mut self, variant: AlertDialogVariant) -> Self {
        self.variant = variant;
        self.options.variant = variant;
        self
    }

    #[must_use]
    pub fn with_confirm(mut self, label: impl Into<String>) -> Self {
        let lbl = label.into();
        self.confirm_label.clone_from(&lbl);
        self.options.primary_action_label = Some(lbl);
        self
    }

    #[must_use]
    pub fn with_secondary(mut self, label: impl Into<String>) -> Self {
        let lbl = label.into();
        self.secondary_label = Some(lbl.clone());
        self.options.secondary_action_label = Some(lbl);
        self
    }

    #[must_use]
    pub fn with_cancel(mut self, label: impl Into<String>) -> Self {
        let lbl = label.into();
        self.cancel_label = Some(lbl.clone());
        self.options.cancel_action_label = lbl;
        self
    }

    #[must_use]
    pub const fn with_open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    #[must_use]
    pub const fn is_open(&self) -> bool {
        self.open
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::AlertDialog
    }

    #[must_use]
    pub const fn accesskit_role(&self) -> Role {
        Role::AlertDialog
    }

    fn button(label: &str, variant: ButtonVariant, treatment: ButtonTreatment) -> ButtonState {
        let mut button = ButtonState::new(label);
        button.options.variant = variant;
        button.options.style = treatment;
        button.treatment = treatment;
        button
    }

    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        if !self.open {
            return View::empty();
        }
        let color = view::content_color(theme, scale, false);
        let title_size = token_length("alert-dialog-title-font-size", scale, 22.0);
        let body_size = token_length("alert-dialog-description-font-size", scale, 16.0);
        let head = View::row()
            .gap(8.0)
            .align_center()
            .with_all(variant_icon(self.variant).map(|name| {
                View::icon(name, title_size, color).target(AlertDialogPart::Icon as u32)
            }))
            .with(
                View::text(self.headline.as_str(), title_size, 700.0, color)
                    .target(AlertDialogPart::Title as u32),
            );
        let confirm = Self::button(
            &self.confirm_label,
            variant_confirm_button(self.variant),
            ButtonTreatment::Fill,
        );
        let outline = |label: &String| {
            Self::button(label, ButtonVariant::Secondary, ButtonTreatment::Outline)
                .view(theme, scale)
        };
        let buttons = View::row()
            .target(AlertDialogPart::ButtonGroup as u32)
            .gap(8.0)
            .justify_end()
            .with_all(self.cancel_label.as_ref().map(outline))
            .with_all(self.secondary_label.as_ref().map(outline))
            .with(confirm.view(theme, scale));
        view::surface(theme, scale)
            .target(AlertDialogPart::Container as u32)
            .min_width(token_length("alert-dialog-minimum-width", scale, 288.0))
            .max_width(token_length("alert-dialog-maximum-width", scale, 480.0))
            .pad_all(24.0)
            .gap(16.0)
            .stretch()
            .radius(16.0)
            .with(head)
            .with(
                View::text(self.description.as_str(), body_size, 400.0, color)
                    .target(AlertDialogPart::Description as u32),
            )
            .with(buttons)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AlertDialogAction {
    Open,
    /// 確認。閉じる。
    Confirm,
    /// 副操作。ラベルがあるときだけ閉じる。
    Secondary,
    /// 取り消し。ラベルがあるときだけ閉じる。
    Cancel,
}

#[derive(Debug, Default, Clone, Copy)]
pub struct AlertDialog;

impl Reducer for AlertDialog {
    type State = AlertDialogState;
    type Action = AlertDialogAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            AlertDialogAction::Open => state.open = true,
            AlertDialogAction::Confirm => state.open = false,
            AlertDialogAction::Secondary if state.secondary_label.is_some() => state.open = false,
            AlertDialogAction::Cancel if state.cancel_label.is_some() => state.open = false,
            AlertDialogAction::Secondary | AlertDialogAction::Cancel => {}
        }
        Effect::none()
    }
}
