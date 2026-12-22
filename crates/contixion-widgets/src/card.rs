//! Card ウィジェット (SDD 準拠)。
//!
//! 静かな見た目は `options.variant` が `Quiet` の状態。
//! 部品は `container` の中に `content` (`header` の `title` と `description`) と、
//! `footer_action` があるときだけ `footer` (`action-button`) を置く。
//! `preview`・`selection`・`focus-indicator` は描かない (`view_with` の中身はそのまま置く)。

use std::ops::{Deref, DerefMut};

use crate::action_button::{ActionButton, ActionButtonAction, ActionButtonState};
use crate::common::resolve_color_or;
use crate::tokens::{Scale, Theme, TokenName, TokenValue, resolve};
use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_design_data::components::{CardOptions, CardPart, CardVariant};

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CardState {
    pub options: CardOptions,
    pub title: String,
    pub subtitle: Option<String>,
    /// `footer` の `action-button` の状態。`None` なら `footer` を描かない。
    pub footer_action: Option<ActionButtonState>,
    pub selected: bool,
    pub horizontal: bool,
    pub disabled: bool,
    pub loading: bool,
    pub hovered: bool,
    pub focused: bool,
    pub active: bool,
}

impl Deref for CardState {
    type Target = CardOptions;
    fn deref(&self) -> &Self::Target {
        &self.options
    }
}

impl DerefMut for CardState {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.options
    }
}

impl CardState {
    #[must_use]
    pub fn is_quiet(&self) -> bool {
        self.options.variant == CardVariant::Quiet
    }

    #[must_use]
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            ..Self::default()
        }
    }

    /// `footer` に文言だけの `action-button` を置く。
    #[must_use]
    pub fn with_footer_action(mut self, label: impl Into<String>) -> Self {
        self.footer_action = Some(ActionButtonState::new().with_label(label));
        self
    }

    /// `footer` の `action-button` の状態ごと差し替える。
    #[must_use]
    pub fn with_footer_action_state(mut self, action: ActionButtonState) -> Self {
        self.footer_action = Some(action);
        self
    }

    #[must_use]
    pub fn min_width(&self, scale: Scale) -> f32 {
        match resolve(TokenName::CardMinimumWidth, Theme::Light, scale) {
            Some(TokenValue::Length(v)) => v,
            _ => 100.0,
        }
    }

    #[must_use]
    pub fn corner_radius(&self, scale: Scale) -> f32 {
        match resolve(TokenName::CornerRadius100, Theme::Light, scale) {
            Some(TokenValue::Length(v)) => v,
            _ => 4.0,
        }
    }

    #[must_use]
    pub fn border_width(&self, scale: Scale) -> f32 {
        match resolve(TokenName::BorderWidth100, Theme::Light, scale) {
            Some(TokenValue::Length(v)) => v,
            _ => 1.0,
        }
    }

    #[must_use]
    pub fn background_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        resolve_color_or(
            Some(TokenName::BackgroundBaseColor),
            theme,
            scale,
            [1.0, 1.0, 1.0, 1.0],
        )
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::Group
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CardAction {
    ToggleSelected,
    SetSelected(bool),
    SetQuiet(bool),
    SetLoading(bool),
    SetHovered(bool),
    SetFocused(bool),
    SetActive(bool),
    /// `footer` の `action-button` への操作。ボタンがなければ何もしない。
    FooterAction(ActionButtonAction),
}

pub struct Card;

contixion_widgets_core::impl_interactive!(CardState, Card, CardAction {
    set_hovered => SetHovered,
    set_active => SetActive,
    set_focused => SetFocused,
});

impl Reducer for Card {
    type State = CardState;
    type Action = CardAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            CardAction::ToggleSelected => {
                if !state.disabled {
                    state.selected = !state.selected;
                }
            }
            CardAction::SetSelected(s) => {
                if !state.disabled {
                    state.selected = s;
                }
            }
            CardAction::SetLoading(loading) => state.loading = loading,
            CardAction::SetHovered(hovered) => state.hovered = hovered && !state.disabled,
            CardAction::SetFocused(focused) => state.focused = focused && !state.disabled,
            CardAction::SetActive(active) => state.active = active && !state.disabled,
            CardAction::FooterAction(action) => {
                if let Some(button) = &mut state.footer_action {
                    let mut reducer = ActionButton;
                    return reducer.reduce(button, action).map(CardAction::FooterAction);
                }
            }
            CardAction::SetQuiet(q) => {
                state.options.variant = if q {
                    CardVariant::Quiet
                } else {
                    CardVariant::Primary
                };
            }
        }
        Effect::none()
    }
}

use crate::progress_circle::ProgressCircleState;
use crate::view::{self, View};

impl CardState {
    #[must_use]
    pub fn view_with(&self, theme: Theme, scale: Scale, content: Vec<View>) -> View {
        let fs = view::font(crate::common::Size::M, scale);
        let (width, color) = self.outline(theme, scale);
        let header = View::row()
            .align_center()
            .target(CardPart::Header as u32)
            .with(
                View::text(
                    self.title.clone(),
                    fs,
                    700.0,
                    view::content_color(theme, scale, self.disabled),
                )
                .target(CardPart::Title as u32),
            );
        let body = View::column()
            .gap(2.0)
            .target(CardPart::Content as u32)
            .with(header)
            .with_all(self.subtitle.as_ref().map(|subtitle| {
                View::text(
                    subtitle.clone(),
                    fs - 2.0,
                    400.0,
                    view::subdued_color(theme, scale),
                )
                .target(CardPart::Description as u32)
            }));
        let footer = self.footer_action.as_ref().map(|action| {
            let mut button = action.clone();
            if self.disabled {
                button.options.is_disabled = true;
            }
            View::row()
                .align_center()
                .target(CardPart::Footer as u32)
                .with(
                    button
                        .view(theme, scale)
                        .target(CardPart::ActionButton as u32),
                )
        });
        let layout = if self.horizontal {
            View::row()
        } else {
            View::column()
        };
        layout
            .min_width(self.min_width(scale))
            .pad_all(16.0)
            .gap(12.0)
            .fill(self.fill(theme, scale))
            .radius(self.corner_radius(scale))
            .border(width, color)
            .target(CardPart::Container as u32)
            .with_all(
                self.loading
                    .then(|| ProgressCircleState::indeterminate().view(theme, scale)),
            )
            .with_all(content)
            .with(body)
            .with_all(footer)
    }

    /// 枠の (幅, 色)。フォーカス、選択、静かな型 (枠なし)、通常の順。
    /// 幅は操作状態で変えず、配置を動かさない。
    fn outline(&self, theme: Theme, scale: Scale) -> (f32, [f32; 4]) {
        if self.focused {
            (
                2.0,
                view::token_color("focus-indicator-color", theme, scale),
            )
        } else if self.selected {
            (2.0, view::accent_color(theme, scale))
        } else if self.is_quiet() {
            (0.0, view::CLEAR)
        } else {
            let step = if self.disabled {
                200
            } else if self.active {
                500
            } else if self.hovered {
                400
            } else {
                300
            };
            (self.border_width(scale), view::gray(step, theme, scale))
        }
    }

    /// 背景。静かな型は枠がないため、ホバーと押下を背景で示す。
    fn fill(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        if self.is_quiet() && self.active {
            view::gray(200, theme, scale)
        } else if self.is_quiet() && self.hovered {
            view::gray(100, theme, scale)
        } else {
            self.background_color(theme, scale)
        }
    }

    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        self.view_with(theme, scale, Vec::new())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn targets(view: &View, out: &mut Vec<u32>) {
        if let Some(target) = view.target {
            out.push(target);
        }
        for child in &view.children {
            targets(child, out);
        }
    }

    fn found(state: &CardState) -> Vec<u32> {
        let mut out = Vec::new();
        targets(&state.view(Theme::Light, Scale::Desktop), &mut out);
        out
    }

    #[test]
    fn content_header_footer_are_targeted() {
        let mut state = CardState::new("title").with_footer_action("Open");
        state.subtitle = Some("subtitle".into());
        let found = found(&state);
        for part in [
            CardPart::Container,
            CardPart::Content,
            CardPart::Header,
            CardPart::Title,
            CardPart::Description,
            CardPart::Footer,
            CardPart::ActionButton,
        ] {
            assert!(found.contains(&(part as u32)), "{part:?}");
        }
    }

    #[test]
    fn footer_is_absent_without_action() {
        let found = found(&CardState::new("title"));
        assert!(!found.contains(&(CardPart::Footer as u32)));
        assert!(!found.contains(&(CardPart::ActionButton as u32)));
    }

    #[test]
    fn footer_action_reaches_the_button() {
        let mut state = CardState::new("title").with_footer_action("Open");
        Card.reduce(
            &mut state,
            CardAction::FooterAction(ActionButtonAction::ToggleSelected),
        );
        assert!(
            state
                .footer_action
                .as_ref()
                .is_some_and(|b| b.options.is_selected)
        );
        // ボタンがなければ何も起きない。
        let mut bare = CardState::new("title");
        Card.reduce(
            &mut bare,
            CardAction::FooterAction(ActionButtonAction::ToggleSelected),
        );
        assert!(bare.footer_action.is_none());
    }
}
