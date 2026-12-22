//! `InlineAlert` ウィジェット (SDD `in-line-alert` 準拠)。文中に置く、見出し・本文・操作を持つ非モーダルの通知。
//!
//! `style` が容器の塗りと枠を決める。`outline` は `background-layer-2-color` の塗りと変種色の枠 (`border-width-200`)、
//! `subtle` は変種の淡い塗り、`bold` は変種の濃い塗りと静的色の文字 (`notice` は黒、他は白)。
//! `neutral` は記号を持たない。`link_label` は `href` のリンク文言で、SDD に宣言がない。
//! 閉じた状態 (`Dismiss`) は何も描かない。

use std::ops::Deref;

use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_design_data::components::InLineAlertPart;
pub use contixion_design_data::components::{
    InLineAlertOptions, InLineAlertStyle, InLineAlertVariant,
};
use contixion_icons::IconName;

use crate::button::ButtonState;
use crate::common::{Size, length_of, token_length};
use crate::link::LinkState;
use crate::tokens::{Scale, Theme, TokenName};
use crate::view::{self, View};

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct InlineAlertState {
    options: InLineAlertOptions,
    pub description: String,
    pub link_label: Option<String>,
    dismissed: bool,
}

impl Deref for InlineAlertState {
    type Target = InLineAlertOptions;

    fn deref(&self) -> &Self::Target {
        &self.options
    }
}

impl InlineAlertState {
    #[must_use]
    pub fn new(description: impl Into<String>) -> Self {
        Self {
            description: description.into(),
            ..Self::default()
        }
    }

    #[must_use]
    pub const fn with_variant(mut self, variant: InLineAlertVariant) -> Self {
        self.options.variant = variant;
        self
    }

    #[must_use]
    pub const fn with_style(mut self, style: InLineAlertStyle) -> Self {
        self.options.style = style;
        self
    }

    #[must_use]
    pub fn with_heading(mut self, heading: impl Into<String>) -> Self {
        self.options.heading = Some(heading.into());
        self
    }

    #[must_use]
    pub fn with_action(mut self, label: impl Into<String>) -> Self {
        self.options.action_label = Some(label.into());
        self
    }

    #[must_use]
    pub fn with_link(mut self, label: impl Into<String>, href: impl Into<String>) -> Self {
        self.link_label = Some(label.into());
        self.options.href = Some(href.into());
        self
    }

    #[must_use]
    pub const fn is_dismissed(&self) -> bool {
        self.dismissed
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::Alert
    }

    const fn variant_name(&self) -> &'static str {
        match self.options.variant {
            InLineAlertVariant::Neutral => "neutral",
            InLineAlertVariant::Informative => "informative",
            InLineAlertVariant::Positive => "positive",
            InLineAlertVariant::Notice => "notice",
            InLineAlertVariant::Negative => "negative",
            InLineAlertVariant::Accent => "accent",
        }
    }

    const fn icon(&self) -> Option<IconName> {
        match self.options.variant {
            InLineAlertVariant::Neutral => None,
            InLineAlertVariant::Informative | InLineAlertVariant::Accent => {
                Some(IconName::InfoCircle)
            }
            InLineAlertVariant::Positive => Some(IconName::CheckmarkCircle),
            InLineAlertVariant::Notice => Some(IconName::AlertTriangle),
            InLineAlertVariant::Negative => Some(IconName::AlertDiamond),
        }
    }

    const fn is_outline(&self) -> bool {
        matches!(self.options.style, InLineAlertStyle::Outline)
    }

    fn token(&self, suffix: &str, theme: Theme, scale: Scale) -> [f32; 4] {
        view::token_color(&format!("{}-{suffix}", self.variant_name()), theme, scale)
    }

    /// 容器の塗り。
    fn fill(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        match self.options.style {
            InLineAlertStyle::Outline => {
                view::token_color("background-layer-2-color", theme, scale)
            }
            InLineAlertStyle::Subtle => self.token("subtle-background-color-default", theme, scale),
            InLineAlertStyle::Bold
                if matches!(self.options.variant, InLineAlertVariant::Neutral) =>
            {
                view::token_color("neutral-subdued-background-color-default", theme, scale)
            }
            InLineAlertStyle::Bold => self.token("background-color-default", theme, scale),
        }
    }

    /// (見出し, 本文) の文字色。
    fn text_colors(&self, theme: Theme, scale: Scale) -> ([f32; 4], [f32; 4]) {
        match self.options.style {
            InLineAlertStyle::Outline => {
                let color = view::content_color(theme, scale, false);
                (color, color)
            }
            InLineAlertStyle::Subtle => {
                (view::gray(900, theme, scale), view::gray(800, theme, scale))
            }
            InLineAlertStyle::Bold => {
                let name = if matches!(self.options.variant, InLineAlertVariant::Notice) {
                    "transparent-static-black-1000"
                } else {
                    "transparent-static-white-1000"
                };
                let color = view::token_color(name, theme, scale);
                (color, color)
            }
        }
    }

    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        if self.dismissed {
            return View::empty();
        }
        let font = view::font(Size::S, scale);
        let line_height = font * length_of(TokenName::LineHeight200, scale);
        let (title_color, body_color) = self.text_colors(theme, scale);
        let icon_color =
            if self.is_outline() || matches!(self.options.style, InLineAlertStyle::Subtle) {
                self.token("visual-color", theme, scale)
            } else {
                title_color
            };
        let (border, border_color) = if self.is_outline() {
            (
                token_length("border-width-200", scale, 2.0),
                self.token("visual-color", theme, scale),
            )
        } else {
            (0.0, view::CLEAR)
        };
        let pad = token_length("spacing-300", scale, 16.0);
        let gap = token_length("spacing-200", scale, 12.0);
        let actions = View::row()
            .gap(gap)
            .align_center()
            .with_all(self.options.href.as_ref().map(|href| {
                let label = self.link_label.as_deref().unwrap_or(href);
                LinkState::new(label, href.as_str())
                    .view(theme, scale)
                    .target(InLineAlertPart::Link as u32)
            }))
            .with_all(self.options.action_label.as_ref().map(|label| {
                ButtonState::new(label.as_str())
                    .view(theme, scale)
                    .target(InLineAlertPart::Button as u32)
            }));
        let has_actions = self.options.href.is_some() || self.options.action_label.is_some();
        let text = View::column()
            .gap(token_length("spacing-100", scale, 8.0))
            .target(InLineAlertPart::Content as u32)
            .with_all(self.options.heading.as_ref().map(|heading| {
                View::text(heading.as_str(), font, 700.0, title_color)
                    .target(InLineAlertPart::Title as u32)
            }))
            .with(
                View::text(self.description.as_str(), font, 400.0, body_color)
                    .height(line_height)
                    .target(InLineAlertPart::Description as u32),
            )
            .with_all(has_actions.then_some(actions));
        View::row()
            .min_width(token_length("banner-minimum-width-large", scale, 240.0))
            .pad_all(pad)
            .gap(gap)
            .fill(self.fill(theme, scale))
            .border(border, border_color)
            .radius(token_length("corner-radius-700", scale, 10.0))
            .target(InLineAlertPart::Container as u32)
            .with_all(self.icon().map(|name| {
                View::icon(
                    name,
                    token_length("workflow-icon-medium", scale, 18.0),
                    icon_color,
                )
                .target(InLineAlertPart::Icon as u32)
            }))
            .with(text)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InlineAlertAction {
    Show,
    Dismiss,
}

#[derive(Debug, Default, Clone, Copy)]
pub struct InlineAlert;

impl Reducer for InlineAlert {
    type State = InlineAlertState;
    type Action = InlineAlertAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        state.dismissed = matches!(action, InlineAlertAction::Dismiss);
        Effect::none()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn nodes(state: &InlineAlertState) -> usize {
        state.view(Theme::Light, Scale::Desktop).node_count()
    }

    #[test]
    fn dismiss_draws_nothing_and_show_restores() {
        let mut state = InlineAlertState::new("body");
        let shown = nodes(&state);
        InlineAlert.reduce(&mut state, InlineAlertAction::Dismiss);
        assert!(state.is_dismissed());
        assert!(nodes(&state) < shown);
        InlineAlert.reduce(&mut state, InlineAlertAction::Show);
        assert_eq!(nodes(&state), shown);
    }

    #[test]
    fn heading_adds_one_node() {
        let plain = InlineAlertState::new("body");
        let headed = plain.clone().with_heading("title");
        assert_eq!(nodes(&headed), nodes(&plain) + 1);
    }

    #[test]
    fn neutral_has_no_icon_others_do() {
        let neutral = InlineAlertState::new("body");
        let negative = neutral.clone().with_variant(InLineAlertVariant::Negative);
        assert_eq!(nodes(&negative), nodes(&neutral) + 1);
    }

    #[test]
    fn parts_are_targeted() {
        fn targets(view: &View, out: &mut Vec<u32>) {
            if let Some(target) = view.target {
                out.push(target);
            }
            for child in &view.children {
                targets(child, out);
            }
        }
        let state = InlineAlertState::new("body")
            .with_variant(InLineAlertVariant::Negative)
            .with_heading("title")
            .with_action("Retry")
            .with_link("More", "https://example.com");
        let mut found = Vec::new();
        targets(&state.view(Theme::Light, Scale::Desktop), &mut found);
        for part in InLineAlertPart::ALL {
            assert!(found.contains(&(part as u32)), "{part:?}");
        }
    }

    #[test]
    fn action_and_link_add_parts() {
        let plain = InlineAlertState::new("body");
        let acted = plain.clone().with_action("Retry");
        let linked = plain.clone().with_link("More", "https://example.com");
        assert!(nodes(&acted) > nodes(&plain));
        assert!(nodes(&linked) > nodes(&plain));
    }
}
