//! Radio ウィジェット (SWC 準拠)。

use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_tokens::{Scale, Theme, TokenName};

use crate::common::{Size, resolve_color_or, resolve_length_or};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RadioState {
    pub label: String,
    pub size: Size,
    pub checked: bool,
    pub disabled: bool,
    pub emphasized: bool,
    pub invalid: bool,
    pub hovered: bool,
    pub focused: bool,
}

impl Default for RadioState {
    fn default() -> Self {
        Self {
            label: String::new(),
            size: Size::M,
            checked: false,
            disabled: false,
            emphasized: false,
            invalid: false,
            hovered: false,
            focused: false,
        }
    }
}

impl RadioState {
    #[must_use]
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            ..Self::default()
        }
    }

    #[must_use]
    pub fn height(&self, scale: Scale) -> f32 {
        let tok = match self.size {
            Size::S => TokenName::ComponentHeight75,
            Size::M => TokenName::ComponentHeight100,
            Size::L => TokenName::ComponentHeight200,
            Size::XL => TokenName::ComponentHeight300,
        };
        resolve_length_or(
            Some(tok),
            Theme::Light,
            scale,
            match self.size {
                Size::S => 24.0,
                Size::M => 32.0,
                Size::L => 40.0,
                Size::XL => 48.0,
            },
        )
    }

    #[must_use]
    pub fn control_size(&self, scale: Scale) -> f32 {
        let tok = match self.size {
            Size::S => TokenName::RadioButtonControlSizeSmall,
            Size::M => TokenName::RadioButtonControlSizeMedium,
            Size::L => TokenName::RadioButtonControlSizeLarge,
            Size::XL => TokenName::RadioButtonControlSizeExtraLarge,
        };
        resolve_length_or(
            Some(tok),
            Theme::Light,
            scale,
            match self.size {
                Size::S => 12.0,
                Size::M => 14.0,
                Size::L => 16.0,
                Size::XL => 18.0,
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
            resolve_color_or(
                Some(TokenName::NeutralContentColorDefault),
                theme,
                scale,
                [0.15, 0.15, 0.15, 1.0],
            )
        }
    }

    #[must_use]
    pub(crate) fn button_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        if self.disabled {
            resolve_color_or(
                Some(TokenName::DisabledContentColor),
                theme,
                scale,
                [0.55, 0.55, 0.55, 1.0],
            )
        } else if self.checked {
            if self.emphasized {
                resolve_color_or(
                    Some(TokenName::AccentColor900),
                    theme,
                    scale,
                    [0.1, 0.45, 0.9, 1.0],
                )
            } else {
                resolve_color_or(
                    Some(TokenName::NeutralBackgroundColorSelectedDefault),
                    theme,
                    scale,
                    [0.2, 0.2, 0.2, 1.0],
                )
            }
        } else {
            self.content_color(theme, scale)
        }
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::RadioButton
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RadioAction {
    Select,
    Hover(bool),
    Focus(bool),
    SetDisabled(bool),
}

#[derive(Debug, Default, Clone, Copy)]
pub struct Radio;

impl Reducer for Radio {
    type State = RadioState;
    type Action = RadioAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        if state.disabled {
            return Effect::none();
        }
        match action {
            RadioAction::Select => {
                state.checked = true;
            }
            RadioAction::Hover(h) => {
                state.hovered = h;
            }
            RadioAction::Focus(f) => {
                state.focused = f;
            }
            RadioAction::SetDisabled(d) => {
                state.disabled = d;
            }
        }
        Effect::none()
    }
}

use crate::view::{self, View};

impl RadioState {
    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let c = self.control_size(scale);
        let thickness = if self.checked { c * 0.3 } else { 2.0 };
        View::row()
            .min_height(self.height(scale))
            .gap(8.0)
            .align_center()
            .with(view::ring(c, thickness, self.button_color(theme, scale)))
            .with(View::text(
                self.label.clone(),
                view::font(self.size, scale),
                400.0,
                self.content_color(theme, scale),
            ))
    }
}
