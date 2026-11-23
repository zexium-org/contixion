//! `ContextualHelp` ウィジェット (SDD 準拠)。アイコンのボタンと、開いたときの説明の面。
//!
//! 面の最小幅は `contextual-help-minimum-width`、見出しは `contextual-help-title-font-size`、
//! 本文は `contextual-help-body-font-size`。ボタンの直径は `component-height-100`。
//! 面の位置決めは `place` と `Popover` の層に任せ、ここでは面の中身だけを組む。

use std::ops::{Deref, DerefMut};

use accesskit::Role;
use contixion_core::{Effect, Reducer};
#[allow(unused_imports)]
pub use contixion_design_data::components::{
    ContextualHelpIcon, ContextualHelpOptions, ContextualHelpPart, ContextualHelpPopoverPlacement,
    ContextualHelpState as SddContextualHelpState,
};
use contixion_icons::IconName;
use contixion_tokens::{Scale, Theme};

use crate::common::token_length;
use crate::view::{self, View};

pub type ContextualHelpVariant = ContextualHelpIcon;

fn help_icon(icon: ContextualHelpIcon) -> IconName {
    match icon {
        ContextualHelpIcon::Help => IconName::HelpCircle,
        ContextualHelpIcon::Info => IconName::InfoCircle,
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ContextualHelpState {
    pub options: ContextualHelpOptions,
    pub title: String,
    pub body: String,
    pub variant: ContextualHelpVariant,
    open: bool,
    disabled: bool,
}

impl Deref for ContextualHelpState {
    type Target = ContextualHelpOptions;
    fn deref(&self) -> &Self::Target {
        &self.options
    }
}

impl DerefMut for ContextualHelpState {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.options
    }
}

impl ContextualHelpState {
    #[must_use]
    pub fn new(title: impl Into<String>, body: impl Into<String>) -> Self {
        Self {
            options: ContextualHelpOptions::default(),
            title: title.into(),
            body: body.into(),
            variant: ContextualHelpVariant::Help,
            open: false,
            disabled: false,
        }
    }

    #[must_use]
    pub fn active_states(&self) -> Vec<SddContextualHelpState> {
        let mut states = Vec::new();
        if self.open {
            states.push(SddContextualHelpState::Open);
        }
        states
    }

    #[must_use]
    pub fn with_variant(mut self, variant: ContextualHelpVariant) -> Self {
        self.variant = variant;
        self.options.icon = variant;
        self
    }

    #[must_use]
    pub const fn with_open(mut self, open: bool) -> Self {
        self.open = open && !self.disabled;
        self
    }

    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        if disabled {
            self.open = false;
        }
        self
    }

    #[must_use]
    pub const fn is_open(&self) -> bool {
        self.open
    }

    #[must_use]
    pub const fn is_disabled(&self) -> bool {
        self.disabled
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::Button
    }

    #[must_use]
    pub const fn accesskit_role(&self) -> Role {
        Role::Button
    }

    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let size = token_length("component-height-100", scale, 32.0);
        let icon_color = if self.disabled {
            view::content_color(theme, scale, true)
        } else {
            view::content_color(theme, scale, false)
        };
        let button = View::row()
            .target(ContextualHelpPart::ActionButton as u32)
            .size(size, size)
            .radius(size)
            .align_center()
            .justify_center()
            .with(View::icon(help_icon(self.variant), size * 0.6, icon_color));
        if !self.open {
            return View::boxed()
                .target(ContextualHelpPart::Container as u32)
                .with(button);
        }
        let title_size = token_length("contextual-help-title-font-size", scale, 18.0);
        let body_size = token_length("contextual-help-body-font-size", scale, 14.0);
        let surface = view::surface(theme, scale)
            .target(ContextualHelpPart::Popover as u32)
            .min_width(token_length("contextual-help-minimum-width", scale, 240.0))
            .pad_all(16.0)
            .gap(8.0)
            .radius(8.0)
            .with(
                View::text(
                    self.title.as_str(),
                    title_size,
                    700.0,
                    view::content_color(theme, scale, false),
                )
                .target(ContextualHelpPart::Title as u32),
            )
            .with(
                View::text(
                    self.body.as_str(),
                    body_size,
                    400.0,
                    view::content_color(theme, scale, false),
                )
                .target(ContextualHelpPart::Description as u32),
            );
        View::column()
            .target(ContextualHelpPart::Container as u32)
            .gap(8.0)
            .with(button)
            .with(surface)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContextualHelpAction {
    Toggle,
    Open,
    Close,
    SetDisabled(bool),
}

#[derive(Debug, Default, Clone, Copy)]
pub struct ContextualHelp;

impl Reducer for ContextualHelp {
    type State = ContextualHelpState;
    type Action = ContextualHelpAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            ContextualHelpAction::SetDisabled(disabled) => {
                state.disabled = disabled;
                if disabled {
                    state.open = false;
                }
            }
            ContextualHelpAction::Toggle if !state.disabled => state.open = !state.open,
            ContextualHelpAction::Open if !state.disabled => state.open = true,
            ContextualHelpAction::Close => state.open = false,
            ContextualHelpAction::Toggle | ContextualHelpAction::Open => {}
        }
        Effect::none()
    }
}
