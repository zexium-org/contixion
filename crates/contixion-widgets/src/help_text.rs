//! `HelpText` ウィジェット (SDD 準拠)。

use std::ops::{Deref, DerefMut};

use accesskit::Role;
use contixion_core::{Effect, Reducer};
pub use contixion_design_data::components::{HelpTextOptions, HelpTextSize, HelpTextVariant};
use contixion_icons::IconName;

use crate::common::{Size, impl_size_conversions, resolve_color_or, resolve_length_or};
use crate::tokens::{Scale, Theme, TokenName};
use crate::view::{self, View};

impl_size_conversions!(HelpTextSize);

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct HelpTextState {
    pub options: HelpTextOptions,
    /// SDD は `hide_icon` だけを持ち、記号の種類は宣言しない。種類はここが唯一の表現である。
    pub icon: Option<IconName>,
}

impl Deref for HelpTextState {
    type Target = HelpTextOptions;

    fn deref(&self) -> &Self::Target {
        &self.options
    }
}

impl DerefMut for HelpTextState {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.options
    }
}

impl HelpTextState {
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            options: HelpTextOptions {
                text: Some(text.into()),
                ..HelpTextOptions::default()
            },
            icon: None,
        }
    }

    #[must_use]
    pub const fn with_variant(mut self, variant: HelpTextVariant) -> Self {
        self.options.variant = variant;
        self
    }

    fn step(&self) -> Size {
        Size::from(self.options.size)
    }

    #[must_use]
    pub fn min_height(&self, scale: Scale) -> f32 {
        let step = self.step();
        let token = step.pick([
            TokenName::ComponentHeight75,
            TokenName::ComponentHeight75,
            TokenName::ComponentHeight100,
            TokenName::ComponentHeight200,
        ]);
        resolve_length_or(
            Some(token),
            Theme::Light,
            scale,
            step.pick([24.0, 24.0, 32.0, 40.0]),
        )
    }

    #[must_use]
    pub fn content_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        if self.is_disabled {
            resolve_color_or(
                Some(TokenName::DisabledContentColor),
                theme,
                scale,
                [0.55, 0.55, 0.55, 1.0],
            )
        } else {
            match self.variant {
                HelpTextVariant::Neutral => resolve_color_or(
                    Some(TokenName::NeutralSubduedContentColorDefault),
                    theme,
                    scale,
                    [0.4, 0.4, 0.4, 1.0],
                ),
                HelpTextVariant::Negative => resolve_color_or(
                    Some(TokenName::NegativeColor900),
                    theme,
                    scale,
                    [0.85, 0.15, 0.15, 1.0],
                ),
            }
        }
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::Paragraph
    }

    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let fs = view::font(self.step(), scale) - 2.0;
        let color = self.content_color(theme, scale);
        View::row()
            .min_height(self.min_height(scale))
            .gap(8.0)
            .align_center()
            .with_all(
                self.icon
                    .filter(|_| !self.hide_icon)
                    .map(|name| View::icon(name, fs * 1.2, color)),
            )
            .with(View::text(
                self.text.as_deref().unwrap_or_default(),
                fs,
                400.0,
                color,
            ))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HelpTextAction {
    SetText(String),
    SetVariant(HelpTextVariant),
    SetDisabled(bool),
}

#[derive(Debug, Default, Clone, Copy)]
pub struct HelpText;

impl Reducer for HelpText {
    type State = HelpTextState;
    type Action = HelpTextAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            HelpTextAction::SetText(text) => state.options.text = Some(text),
            HelpTextAction::SetVariant(variant) => state.options.variant = variant,
            HelpTextAction::SetDisabled(disabled) => state.options.is_disabled = disabled,
        }
        Effect::none()
    }
}
