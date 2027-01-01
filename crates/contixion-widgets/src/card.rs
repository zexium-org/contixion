//! Card (SDD). No separate `focus-indicator` node: the container border serves, since layout cannot
//! overlay a full-size node on an auto-sized card.

use std::ops::{Deref, DerefMut};

use crate::action_button::{ActionButton, ActionButtonAction, ActionButtonState};
use crate::common::{resolve_color_or, token_length};
use crate::tokens::{Scale, Theme, TokenName, TokenValue, resolve};
use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_design_data::components::{CardOptions, CardPart, CardVariant};
use contixion_icons::IconName;

#[derive(Debug, Clone, PartialEq, Default)]
pub struct CardState {
    pub options: CardOptions,
    pub title: String,
    pub description: Option<String>,
    pub footer_action: Option<ActionButtonState>,
    pub selectable: bool,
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

    #[must_use]
    pub fn with_footer_action(mut self, label: impl Into<String>) -> Self {
        self.footer_action = Some(ActionButtonState::new().with_label(label));
        self
    }

    #[must_use]
    pub fn with_footer_action_state(mut self, action: ActionButtonState) -> Self {
        self.footer_action = Some(action);
        self
    }

    #[must_use]
    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    #[deprecated(note = "subtitle was renamed to description; use with_description")]
    #[must_use]
    pub fn with_subtitle(self, subtitle: impl Into<String>) -> Self {
        self.with_description(subtitle)
    }

    #[deprecated(note = "subtitle was renamed to description")]
    #[must_use]
    pub fn subtitle(&self) -> Option<&str> {
        self.description.as_deref()
    }

    #[deprecated(note = "subtitle was renamed to description")]
    pub fn set_subtitle(&mut self, subtitle: Option<String>) {
        self.description = subtitle;
    }

    #[must_use]
    pub const fn with_selectable(mut self, selectable: bool) -> Self {
        self.selectable = selectable;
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
            .with_all(self.description.as_ref().map(|description| {
                View::text(
                    description.clone(),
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
        let preview = self.preview(theme, scale, content);
        let selection = self.selection(theme, scale);
        let layout = if self.horizontal {
            View::row()
        } else {
            View::column()
        };
        layout
            .min_width(self.min_width(scale))
            .pad_all(16.0)
            .gap(12.0)
            .stretch()
            .fill(self.fill(theme, scale))
            .radius(self.corner_radius(scale))
            .border(width, color)
            .target(CardPart::Container as u32)
            .with_all(selection)
            .with_all(preview)
            .with(body)
            .with_all(footer)
    }

    fn preview(&self, theme: Theme, scale: Scale, content: Vec<View>) -> Option<View> {
        if content.is_empty() && !self.loading {
            return None;
        }
        let fill = if self.loading {
            view::token_color("card-background-loading-color", theme, scale)
        } else {
            view::token_color("card-background-well-color", theme, scale)
        };
        Some(
            View::column()
                .min_height(token_length("card-preview-minimum-height", scale, 100.0))
                .align_center()
                .justify_center()
                .fill(fill)
                .radius(self.corner_radius(scale))
                .target(CardPart::Preview as u32)
                .with_all(content)
                .with_all(
                    self.loading
                        .then(|| ProgressCircleState::indeterminate().view(theme, scale)),
                ),
        )
    }

    /// Negative margins cancel its flow space so it overlays the top-left corner.
    fn selection(&self, theme: Theme, scale: Scale) -> Option<View> {
        if !(self.selected || (self.selectable && (self.hovered || self.focused))) {
            return None;
        }
        let size = token_length("card-selection-background-size", scale, 32.0);
        let mut plate_color = view::token_color("card-selection-background-color", theme, scale);
        plate_color[3] = token_length("card-selection-background-color-opacity", scale, 0.85);
        let side = 16.0;
        let control = View::row()
            .size(side, side)
            .radius(side * 0.25)
            .align_center()
            .justify_center();
        let control = if self.selected {
            control
                .fill(view::accent_color(theme, scale))
                .with(View::icon(
                    IconName::Checkmark,
                    side,
                    view::white(theme, scale),
                ))
        } else {
            control.border(2.0, view::content_color(theme, scale, self.disabled))
        };
        let margin = if self.horizontal {
            [-16.0, -16.0, 4.0 - size, 0.0]
        } else {
            [-16.0, -16.0, 0.0, 4.0 - size]
        };
        Some(
            View::row()
                .size(size, size)
                .margin(margin[0], margin[1], margin[2], margin[3])
                .align_center()
                .justify_center()
                .fill(plate_color)
                .radius(self.corner_radius(scale))
                .target(CardPart::Selection as u32)
                .with(control),
        )
    }

    /// Width does not change with interaction state, to keep layout stable.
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
mod tests;
