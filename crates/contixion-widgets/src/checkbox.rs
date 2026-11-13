//! Checkbox ウィジェット (SWC 準拠)。

use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_tokens::{Scale, Theme, TokenName};

use crate::common::{Size, resolve_color_or, resolve_length_or};

#[derive(Debug, Clone, PartialEq)]
pub struct CheckboxState {
    pub label: String,
    pub size: Size,
    pub checked: bool,
    pub indeterminate: bool,
    pub disabled: bool,
    pub emphasized: bool,
    pub invalid: bool,
    pub hovered: bool,
    pub focused: bool,
}

impl Default for CheckboxState {
    fn default() -> Self {
        Self {
            label: String::new(),
            size: Size::M,
            checked: false,
            indeterminate: false,
            disabled: false,
            emphasized: false,
            invalid: false,
            hovered: false,
            focused: false,
        }
    }
}

impl CheckboxState {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            ..Self::default()
        }
    }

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

    pub fn control_size(&self, scale: Scale) -> f32 {
        let tok = match self.size {
            Size::S => TokenName::CheckboxControlSizeSmall,
            Size::M => TokenName::CheckboxControlSizeMedium,
            Size::L => TokenName::CheckboxControlSizeLarge,
            Size::XL => TokenName::CheckboxControlSizeExtraLarge,
        };
        resolve_length_or(
            Some(tok),
            Theme::Light,
            scale,
            match self.size {
                Size::S => 14.0,
                Size::M => 16.0,
                Size::L => 18.0,
                Size::XL => 20.0,
            },
        )
    }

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

    pub fn box_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        if self.disabled {
            resolve_color_or(
                Some(TokenName::DisabledContentColor),
                theme,
                scale,
                [0.55, 0.55, 0.55, 1.0],
            )
        } else if self.invalid {
            resolve_color_or(
                Some(TokenName::NegativeColor900),
                theme,
                scale,
                [0.85, 0.15, 0.15, 1.0],
            )
        } else if self.checked || self.indeterminate {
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

    pub fn role(&self) -> Role {
        Role::CheckBox
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum CheckboxAction {
    Toggle,
    SetChecked(bool),
    SetIndeterminate(bool),
    Hover(bool),
    Focus(bool),
    SetDisabled(bool),
}

#[derive(Debug, Default, Clone, Copy)]
pub struct Checkbox;

impl Reducer for Checkbox {
    type State = CheckboxState;
    type Action = CheckboxAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        if state.disabled {
            return Effect::none();
        }
        match action {
            CheckboxAction::Toggle => {
                if state.indeterminate {
                    state.indeterminate = false;
                    state.checked = true;
                } else {
                    state.checked = !state.checked;
                }
                Effect::none()
            }
            CheckboxAction::SetChecked(val) => {
                state.checked = val;
                state.indeterminate = false;
                Effect::none()
            }
            CheckboxAction::SetIndeterminate(val) => {
                state.indeterminate = val;
                Effect::none()
            }
            CheckboxAction::Hover(h) => {
                state.hovered = h;
                Effect::none()
            }
            CheckboxAction::Focus(f) => {
                state.focused = f;
                Effect::none()
            }
            CheckboxAction::SetDisabled(d) => {
                state.disabled = d;
                Effect::none()
            }
        }
    }
}

use crate::view::{self, View};

impl CheckboxState {
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let c = self.control_size(scale);
        let color = self.box_color(theme, scale);
        let filled = self.checked || self.indeterminate;
        let mark = if self.indeterminate {
            "\u{2212}"
        } else {
            "\u{2713}"
        };
        let mut control = View::row()
            .size(c, c)
            .radius(c * 0.25)
            .align_center()
            .justify_center();
        control = if filled {
            control
                .fill(color)
                .with(View::text(mark, c * 0.8, 700.0, view::white(theme, scale)))
        } else {
            control.border(2.0, color)
        };
        View::row()
            .min_height(self.height(scale))
            .gap(8.0)
            .align_center()
            .with(control)
            .with(View::text(
                self.label.clone(),
                view::font(self.size, scale),
                400.0,
                self.content_color(theme, scale),
            ))
    }
}
