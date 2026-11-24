//! `AlertDialog` ウィジェット (SDD 準拠)。`Dialog` の拡張で、確認・警告・破壊的操作の応答を求める。
//!
//! 寸法: 幅は `alert-dialog-minimum-width` 以上 `alert-dialog-maximum-width` 以下、
//! 見出しは `alert-dialog-title-font-size`、説明は `alert-dialog-description-font-size`。
//! ボタンは確認、副操作、取り消しの順に並ぶ。確認ボタンは `Destructive` と `Error` で否定色になる。

use std::ops::{Deref, DerefMut};

use crate::tokens::{Scale, Theme};
use accesskit::Role;
use contixion_core::{Effect, Reducer};
pub use contixion_design_data::components::AlertDialogVariant;
use contixion_design_data::components::{AlertDialogOptions, AlertDialogPart};
use contixion_icons::IconName;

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
    /// 取り消しボタンを出すか。SDD の `cancelActionLabel` は「未定義なら非表示」だが、生成型は
    /// 既定値を持つ `String` で未定義を表せないため、表示の有無だけをここに持つ。
    has_cancel: bool,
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
        Self {
            options: AlertDialogOptions {
                title: Some(headline.into()),
                description: Some(description.into()),
                primary_action_label: Some("Confirm".to_owned()),
                ..AlertDialogOptions::default()
            },
            has_cancel: false,
            open: true,
        }
    }

    #[must_use]
    pub const fn with_variant(mut self, variant: AlertDialogVariant) -> Self {
        self.options.variant = variant;
        self
    }

    #[must_use]
    pub fn with_confirm(mut self, label: impl Into<String>) -> Self {
        self.options.primary_action_label = Some(label.into());
        self
    }

    #[must_use]
    pub fn with_secondary(mut self, label: impl Into<String>) -> Self {
        self.options.secondary_action_label = Some(label.into());
        self
    }

    #[must_use]
    pub fn with_cancel(mut self, label: impl Into<String>) -> Self {
        self.options.cancel_action_label = label.into();
        self.has_cancel = true;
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
                View::text(
                    self.title.as_deref().unwrap_or_default(),
                    title_size,
                    700.0,
                    color,
                )
                .target(AlertDialogPart::Title as u32),
            );
        let confirm = Self::button(
            self.primary_action_label.as_deref().unwrap_or_default(),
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
            .with_all(
                self.has_cancel
                    .then(|| outline(&self.options.cancel_action_label)),
            )
            .with_all(self.secondary_action_label.as_ref().map(outline))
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
                View::text(
                    self.description.as_deref().unwrap_or_default(),
                    body_size,
                    400.0,
                    color,
                )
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
            AlertDialogAction::Secondary if state.secondary_action_label.is_some() => {
                state.open = false;
            }
            AlertDialogAction::Cancel if state.has_cancel => state.open = false,
            AlertDialogAction::Secondary | AlertDialogAction::Cancel => {}
        }
        Effect::none()
    }
}
