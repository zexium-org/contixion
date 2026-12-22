//! `ContextualHelp` ウィジェット (SDD 準拠)。アイコンのボタンと、開いたときの説明の面。
//!
//! 面の最小幅は `contextual-help-minimum-width`、見出しは `contextual-help-title-font-size`、
//! 本文は `contextual-help-body-font-size`。ボタンの直径は `component-height-100`。
//! 面の位置決めは `place` と `Popover` の層に任せ、ここでは面の中身だけを組む。
//! action-button の押下で開閉し、`PressOutside` と `Dismiss` は開いているときだけ閉じる
//! (`is_open` が `aria-expanded`、ボタンは `aria-haspopup="dialog"`)。

use std::ops::{Deref, DerefMut};

use crate::tokens::{Scale, Theme};
use accesskit::{HasPopup, Node as AccessNode, NodeId as AccessNodeId, Role};
use contixion_core::{Effect, Reducer};
use contixion_design_data::components::{
    ContextualHelpIcon, ContextualHelpOptions, ContextualHelpPart,
    ContextualHelpState as SddContextualHelpState,
};
use contixion_icons::IconName;

use crate::common::token_length;
use crate::view::{self, View};

pub type ContextualHelpVariant = ContextualHelpIcon;

const fn help_icon(icon: ContextualHelpIcon) -> IconName {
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
    pub const fn with_variant(mut self, variant: ContextualHelpVariant) -> Self {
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

    /// action-button の `aria-expanded` に対応する開閉状態。
    #[must_use]
    pub const fn aria_expanded(&self) -> bool {
        self.open
    }

    /// action-button の `aria-haspopup`。
    #[must_use]
    pub const fn aria_haspopup(&self) -> &'static str {
        "dialog"
    }

    /// action-button の注釈。`view` のボタンと `accesskit_node` の両方がこれを使う。
    #[must_use]
    pub const fn aria(&self) -> view::Aria {
        view::Aria::new(Role::Button)
            .expanded(self.aria_expanded())
            .has_popup(HasPopup::Dialog)
    }

    /// action-button の AccessKit ノード。`popup` は開いている面 (`Role::Dialog`) の
    /// `NodeId` (`aria-controls`)。閉じているときは `None` を渡す。
    #[must_use]
    pub fn accesskit_node(&self, popup: Option<AccessNodeId>) -> AccessNode {
        self.aria().accesskit_node(popup)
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
            .aria(self.aria())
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
            .aria(view::Aria::new(Role::Dialog))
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
    /// 外側の押下。開いているときだけ閉じる (SDD `press-outside`)。
    PressOutside,
    /// 閉じる要求 (`Escape` など)。開いているときだけ閉じる。
    Dismiss,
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
            ContextualHelpAction::Close
            | ContextualHelpAction::PressOutside
            | ContextualHelpAction::Dismiss => state.open = false,
            ContextualHelpAction::Toggle | ContextualHelpAction::Open => {}
        }
        Effect::none()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn act(state: &mut ContextualHelpState, action: ContextualHelpAction) {
        let _ = ContextualHelp.reduce(state, action);
    }

    #[test]
    fn press_outside_and_dismiss_close_only_when_open() {
        let mut state = ContextualHelpState::new("Title", "Body");
        assert_eq!(state.aria_haspopup(), "dialog");
        act(&mut state, ContextualHelpAction::PressOutside);
        assert!(!state.is_open());
        act(&mut state, ContextualHelpAction::Toggle);
        assert!(state.is_open() && state.aria_expanded());
        act(&mut state, ContextualHelpAction::PressOutside);
        assert!(!state.is_open());
        act(&mut state, ContextualHelpAction::Open);
        act(&mut state, ContextualHelpAction::Dismiss);
        assert!(!state.is_open());
    }

    #[test]
    fn aria_wiring_reaches_view_and_accesskit_node() {
        let mut state = ContextualHelpState::new("Title", "Body");
        let node = state.accesskit_node(None);
        assert_eq!(node.role(), Role::Button);
        assert_eq!(node.is_expanded(), Some(false));
        assert_eq!(node.has_popup(), Some(HasPopup::Dialog));
        assert!(node.controls().is_empty());
        // 閉じているときはボタンだけが注釈される。
        let view = state.view(Theme::Light, Scale::Desktop);
        assert_eq!(view.children[0].aria, Some(state.aria()));

        act(&mut state, ContextualHelpAction::Toggle);
        let popup = AccessNodeId(3);
        let node = state.accesskit_node(Some(popup));
        assert_eq!(node.is_expanded(), Some(true));
        assert_eq!(node.controls(), [popup]);
        let view = state.view(Theme::Light, Scale::Desktop);
        assert_eq!(view.children[0].aria.and_then(|a| a.expanded), Some(true));
        assert_eq!(view.children[1].aria.map(|a| a.role), Some(Role::Dialog));
    }
}
