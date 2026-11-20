//! `ContextualHelp` ウィジェット (SWC)。アイコンのボタンと、開いたときの説明の面。
//!
//! 面の最小幅は `contextual-help-minimum-width`、見出しは `contextual-help-title-font-size`、
//! 本文は `contextual-help-body-font-size`。ボタンの直径は `component-height-100`。
//! 面の位置決めは `place` と `Popover` の層に任せ、ここでは面の中身だけを組む。

use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_icons::IconName;
use contixion_tokens::{Scale, Theme};

use crate::common::token_length;
use crate::view::{self, View};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ContextualHelpVariant {
    #[default]
    Help,
    Info,
}

impl ContextualHelpVariant {
    const fn icon(self) -> IconName {
        match self {
            Self::Help => IconName::HelpCircle,
            Self::Info => IconName::InfoCircle,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContextualHelpState {
    pub title: String,
    pub body: String,
    pub variant: ContextualHelpVariant,
    open: bool,
    disabled: bool,
}

impl ContextualHelpState {
    #[must_use]
    pub fn new(title: impl Into<String>, body: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            body: body.into(),
            variant: ContextualHelpVariant::Help,
            open: false,
            disabled: false,
        }
    }

    #[must_use]
    pub const fn with_variant(mut self, variant: ContextualHelpVariant) -> Self {
        self.variant = variant;
        self
    }

    #[must_use]
    pub const fn with_open(mut self, open: bool) -> Self {
        self.open = open && !self.disabled;
        self
    }

    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.set_disabled(disabled);
        self
    }

    const fn set_disabled(&mut self, disabled: bool) {
        self.disabled = disabled;
        if disabled {
            self.open = false;
        }
    }

    #[must_use]
    pub const fn is_open(&self) -> bool {
        self.open
    }

    #[must_use]
    pub const fn is_disabled(&self) -> bool {
        self.disabled
    }

    /// ボタンの役割。
    #[must_use]
    pub const fn role(&self) -> Role {
        Role::Button
    }

    /// 円形のボタン。
    #[must_use]
    pub fn trigger_view(&self, theme: Theme, scale: Scale) -> View {
        let diameter = token_length("component-height-100", scale, 32.0);
        View::row()
            .size(diameter, diameter)
            .radius(diameter)
            .align_center()
            .justify_center()
            .with(View::icon(
                self.variant.icon(),
                diameter * 0.6,
                view::content_color(theme, scale, self.disabled),
            ))
    }

    /// 開いたときの説明の面。
    #[must_use]
    pub fn panel_view(&self, theme: Theme, scale: Scale) -> View {
        let color = view::content_color(theme, scale, false);
        view::surface(theme, scale)
            .min_width(token_length("contextual-help-minimum-width", scale, 268.0))
            .pad_all(16.0)
            .gap(8.0)
            .stretch()
            .with(View::text(
                self.title.as_str(),
                token_length("contextual-help-title-font-size", scale, 16.0),
                700.0,
                color,
            ))
            .with(View::text(
                self.body.as_str(),
                token_length("contextual-help-body-font-size", scale, 14.0),
                400.0,
                color,
            ))
    }

    /// ボタンと、開いていればその下に面を縦に並べる。
    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        View::column()
            .gap(4.0)
            .with(self.trigger_view(theme, scale))
            .with_all(self.open.then(|| self.panel_view(theme, scale)))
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
            ContextualHelpAction::SetDisabled(disabled) => state.set_disabled(disabled),
            ContextualHelpAction::Close => state.open = false,
            _ if state.disabled => {}
            ContextualHelpAction::Toggle => state.open = !state.open,
            ContextualHelpAction::Open => state.open = true,
        }
        Effect::none()
    }
}
