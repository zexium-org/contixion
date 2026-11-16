//! `HelpText` ウィジェット (SWC 準拠)。

use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_icons::IconName;
use contixion_tokens::{Scale, Theme, TokenName};

use crate::common::{Size, resolve_color_or, resolve_length_or};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum HelpTextVariant {
    #[default]
    Neutral,
    Negative,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HelpTextState {
    pub text: String,
    pub variant: HelpTextVariant,
    pub size: Size,
    pub disabled: bool,
    pub icon: Option<IconName>,
}

impl Default for HelpTextState {
    fn default() -> Self {
        Self {
            text: String::new(),
            variant: HelpTextVariant::Neutral,
            size: Size::M,
            disabled: false,
            icon: None,
        }
    }
}

impl HelpTextState {
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            ..Self::default()
        }
    }

    #[must_use]
    pub const fn with_variant(mut self, variant: HelpTextVariant) -> Self {
        self.variant = variant;
        self
    }

    #[must_use]
    pub fn min_height(&self, scale: Scale) -> f32 {
        let tok = match self.size {
            Size::S | Size::M => TokenName::ComponentHeight75,
            Size::L => TokenName::ComponentHeight100,
            Size::XL => TokenName::ComponentHeight200,
        };
        resolve_length_or(
            Some(tok),
            Theme::Light,
            scale,
            match self.size {
                Size::S | Size::M => 24.0,
                Size::L => 32.0,
                Size::XL => 40.0,
            },
        )
    }

    #[must_use]
    pub fn content_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        if self.disabled {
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
            HelpTextAction::SetText(text) => {
                state.text = text;
            }
            HelpTextAction::SetVariant(v) => {
                state.variant = v;
            }
            HelpTextAction::SetDisabled(disabled) => {
                state.disabled = disabled;
            }
        }
        Effect::none()
    }
}

use crate::view::{self, View};

impl HelpTextState {
    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let fs = view::font(self.size, scale) - 2.0;
        let color = self.content_color(theme, scale);
        View::row()
            .min_height(self.min_height(scale))
            .gap(8.0)
            .align_center()
            .with_all(self.icon.map(|name| View::icon(name, fs * 1.2, color)))
            .with(View::text(self.text.clone(), fs, 400.0, color))
    }
}
