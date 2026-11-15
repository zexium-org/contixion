//! Card ウィジェット。

use crate::common::resolve_color_or;
use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_tokens::{Scale, Theme, TokenName, TokenValue, resolve};

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CardState {
    pub title: String,
    pub subtitle: Option<String>,
    pub selected: bool,
    pub quiet: bool,
    pub horizontal: bool,
    pub disabled: bool,
}

impl CardState {
    #[must_use]
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            ..Self::default()
        }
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
}

pub struct Card;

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
            CardAction::SetQuiet(q) => {
                state.quiet = q;
            }
        }
        Effect::none()
    }
}

use crate::view::{self, View};

impl CardState {
    #[must_use]
    pub fn view_with(&self, theme: Theme, scale: Scale, content: Vec<View>) -> View {
        let fs = view::font(crate::common::Size::M, scale);
        let (width, color) = if self.selected {
            (2.0, view::accent_color(theme, scale))
        } else if self.quiet {
            (0.0, view::CLEAR)
        } else {
            (self.border_width(scale), view::gray(300, theme, scale))
        };
        let mut body = View::column().gap(2.0).with(View::text(
            self.title.clone(),
            fs,
            700.0,
            view::content_color(theme, scale, self.disabled),
        ));
        if let Some(subtitle) = &self.subtitle {
            body = body.with(View::text(
                subtitle.clone(),
                fs - 2.0,
                400.0,
                view::subdued_color(theme, scale),
            ));
        }
        let layout = if self.horizontal {
            View::row()
        } else {
            View::column()
        };
        layout
            .min_width(self.min_width(scale))
            .pad_all(16.0)
            .gap(12.0)
            .fill(self.background_color(theme, scale))
            .radius(self.corner_radius(scale))
            .border(width, color)
            .with_all(content)
            .with(body)
    }

    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        self.view_with(theme, scale, Vec::new())
    }
}
