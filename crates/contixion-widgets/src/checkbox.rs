//! Checkbox ウィジェット (SWC 準拠)。

use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_icons::IconName;
use contixion_tokens::{Scale, Theme, TokenName};

use crate::common::{Size, resolve_color_or, resolve_length_or};

#[derive(Debug, Clone, PartialEq, Eq)]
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

    /// 不確定の記号 (`UiDash`) の一辺。
    #[must_use]
    pub fn dash_icon_size(&self, scale: Scale) -> f32 {
        let (token, fallback) = match self.size {
            Size::S => (TokenName::DashIconSize75, 8.0),
            Size::M => (TokenName::DashIconSize100, 10.0),
            Size::L => (TokenName::DashIconSize200, 12.0),
            Size::XL => (TokenName::DashIconSize300, 12.0),
        };
        resolve_length_or(Some(token), Theme::Light, scale, fallback)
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
    pub(crate) fn box_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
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

    /// 選択面に重ねる記号の色。強調・無効の塗りは白、中立の塗りは反転色。
    #[must_use]
    pub(crate) fn mark_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        if self.emphasized || self.invalid {
            view::white(theme, scale)
        } else {
            view::inverse_color(theme, scale)
        }
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::CheckBox
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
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
            }
            CheckboxAction::SetChecked(val) => {
                state.checked = val;
                state.indeterminate = false;
            }
            CheckboxAction::SetIndeterminate(val) => {
                state.indeterminate = val;
            }
            CheckboxAction::Hover(h) => {
                state.hovered = h;
            }
            CheckboxAction::Focus(f) => {
                state.focused = f;
            }
            CheckboxAction::SetDisabled(d) => {
                state.disabled = d;
            }
        }
        Effect::none()
    }
}

use crate::view::{self, View};

impl CheckboxState {
    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let c = self.control_size(scale);
        let color = self.box_color(theme, scale);
        let filled = self.checked || self.indeterminate;
        let mark_color = self.mark_color(theme, scale);
        let mark = if self.indeterminate {
            View::icon(IconName::UiDash, self.dash_icon_size(scale), mark_color)
        } else {
            View::icon(IconName::Checkmark, c, mark_color)
        };
        let mut control = View::row()
            .size(c, c)
            .radius(c * 0.25)
            .align_center()
            .justify_center();
        control = if filled {
            control.fill(color).with(mark)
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
