//! `FieldLabel` ウィジェット (SWC 準拠)。

use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_icons::IconName;
use contixion_tokens::{Scale, Theme, TokenName, token_by_name};

use crate::common::{Size, resolve_color_or, resolve_length_or};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum SideAligned {
    #[default]
    None,
    Start,
    End,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldLabelState {
    pub label: String,
    pub size: Size,
    pub required: bool,
    pub disabled: bool,
    pub side_aligned: SideAligned,
}

impl Default for FieldLabelState {
    fn default() -> Self {
        Self {
            label: String::new(),
            size: Size::M,
            required: false,
            disabled: false,
            side_aligned: SideAligned::None,
        }
    }
}

impl FieldLabelState {
    #[must_use]
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            ..Self::default()
        }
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

    /// 必須の記号 (`UiAsterisk`) の一辺。
    #[must_use]
    pub fn asterisk_icon_size(&self, scale: Scale) -> f32 {
        let (token, fallback) = match self.size {
            Size::S => (TokenName::AsteriskIconSize75, 8.0),
            Size::M => (TokenName::AsteriskIconSize100, 8.0),
            Size::L => (TokenName::AsteriskIconSize200, 10.0),
            Size::XL => (TokenName::AsteriskIconSize300, 10.0),
        };
        resolve_length_or(Some(token), Theme::Light, scale, fallback)
    }

    #[must_use]
    pub fn text_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        if self.disabled {
            resolve_color_or(
                Some(TokenName::DisabledContentColor),
                theme,
                scale,
                [0.55, 0.55, 0.55, 1.0],
            )
        } else {
            resolve_color_or(
                Some(TokenName::NeutralSubduedContentColorDefault),
                theme,
                scale,
                [0.4, 0.4, 0.4, 1.0],
            )
        }
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::Label
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FieldLabelAction {
    SetLabel(String),
    SetDisabled(bool),
    SetRequired(bool),
}

#[derive(Debug, Default, Clone, Copy)]
pub struct FieldLabel;

impl Reducer for FieldLabel {
    type State = FieldLabelState;
    type Action = FieldLabelAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            FieldLabelAction::SetLabel(label) => {
                state.label = label;
            }
            FieldLabelAction::SetDisabled(disabled) => {
                state.disabled = disabled;
            }
            FieldLabelAction::SetRequired(required) => {
                state.required = required;
            }
        }
        Effect::none()
    }
}

use crate::view::{self, View};

impl FieldLabelState {
    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let fs = view::font(self.size, scale);
        let mut v = View::row()
            .min_height(self.min_height(scale))
            .gap(2.0)
            .align_center()
            .with(View::text(
                self.label.clone(),
                fs,
                400.0,
                self.text_color(theme, scale),
            ));
        if self.required {
            let negative = resolve_color_or(
                token_by_name("negative-color-900"),
                theme,
                scale,
                [0.85, 0.1, 0.1, 1.0],
            );
            v = v.with(View::icon(
                IconName::UiAsterisk,
                self.asterisk_icon_size(scale),
                negative,
            ));
        }
        v
    }
}
