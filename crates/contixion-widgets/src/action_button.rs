//! `ActionButton` ウィジェット (SDD 準拠)。

use std::ops::{Deref, DerefMut};

use accesskit::Role;
use contixion_core::{Effect, Reducer};
#[allow(unused_imports)]
pub use contixion_design_data::components::{
    ActionButtonOptions, ActionButtonPart, ActionButtonSize,
    ActionButtonState as SddActionButtonState, ActionButtonStaticColor,
};
use contixion_icons::IconName;
use contixion_tokens::{Scale, Theme, TokenName, token_by_name};

use crate::common::{Size, resolve_color_or, resolve_length_or};
use crate::view::{self, View};

impl From<Size> for ActionButtonSize {
    fn from(size: Size) -> Self {
        match size {
            Size::S => Self::S,
            Size::M => Self::M,
            Size::L => Self::L,
            Size::XL => Self::Xl,
        }
    }
}

impl From<ActionButtonSize> for Size {
    fn from(size: ActionButtonSize) -> Self {
        match size {
            ActionButtonSize::Xs | ActionButtonSize::S => Self::S,
            ActionButtonSize::M => Self::M,
            ActionButtonSize::L => Self::L,
            ActionButtonSize::Xl => Self::XL,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActionButtonState {
    pub label: Option<String>,
    pub icon: Option<IconName>,
    pub options: ActionButtonOptions,
    pub quiet: bool,
    pub emphasized: bool,
    pub selected: bool,
    pub disabled: bool,
    pub hovered: bool,
    pub focused: bool,
    pub active: bool,
}

impl Default for ActionButtonState {
    fn default() -> Self {
        Self {
            label: None,
            icon: None,
            options: ActionButtonOptions::default(),
            quiet: false,
            emphasized: false,
            selected: false,
            disabled: false,
            hovered: false,
            focused: false,
            active: false,
        }
    }
}

impl Deref for ActionButtonState {
    type Target = ActionButtonOptions;

    fn deref(&self) -> &Self::Target {
        &self.options
    }
}

impl DerefMut for ActionButtonState {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.options
    }
}

impl ActionButtonState {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn with_label(mut self, label: impl Into<String>) -> Self {
        let l = label.into();
        self.label = Some(l.clone());
        self.options.label = Some(l);
        self
    }

    #[must_use]
    pub fn with_icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    #[must_use]
    pub fn with_size(mut self, size: impl Into<ActionButtonSize>) -> Self {
        self.options.size = size.into();
        self
    }

    #[must_use]
    pub const fn with_quiet(mut self, quiet: bool) -> Self {
        self.quiet = quiet;
        self.options.is_quiet = quiet;
        self
    }

    #[must_use]
    pub const fn with_emphasized(mut self, emphasized: bool) -> Self {
        self.emphasized = emphasized;
        self.options.is_emphasized = emphasized;
        self
    }

    #[must_use]
    pub const fn with_selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self.options.is_selected = selected;
        self
    }

    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self.options.is_disabled = disabled;
        self
    }

    #[must_use]
    pub fn is_quiet_effective(&self) -> bool {
        self.quiet || self.options.is_quiet
    }

    #[must_use]
    pub fn is_emphasized_effective(&self) -> bool {
        self.emphasized || self.options.is_emphasized
    }

    #[must_use]
    pub fn is_selected_effective(&self) -> bool {
        self.selected || self.options.is_selected
    }

    #[must_use]
    pub fn is_disabled_effective(&self) -> bool {
        self.disabled || self.options.is_disabled
    }

    #[must_use]
    pub fn active_states(&self) -> Vec<SddActionButtonState> {
        let mut states = Vec::new();
        if self.hovered {
            states.push(SddActionButtonState::Hover);
        }
        if self.focused {
            states.push(SddActionButtonState::KeyboardFocus);
        }
        if self.active {
            states.push(SddActionButtonState::Down);
        }
        states
    }

    #[must_use]
    pub fn height(&self, scale: Scale) -> f32 {
        let token = match self.options.size {
            ActionButtonSize::Xs | ActionButtonSize::S => TokenName::ComponentHeight75,
            ActionButtonSize::M => TokenName::ComponentHeight100,
            ActionButtonSize::L => TokenName::ComponentHeight200,
            ActionButtonSize::Xl => TokenName::ComponentHeight300,
        };
        resolve_length_or(Some(token), Theme::Light, scale, 32.0)
    }

    #[must_use]
    pub fn corner_radius(&self, scale: Scale) -> f32 {
        let token = match self.options.size {
            ActionButtonSize::Xs | ActionButtonSize::S => token_by_name("corner-radius-75"),
            ActionButtonSize::M => token_by_name("corner-radius-100"),
            ActionButtonSize::L => token_by_name("corner-radius-200"),
            ActionButtonSize::Xl => token_by_name("corner-radius-300"),
        };
        resolve_length_or(token, Theme::Light, scale, 4.0)
    }

    #[must_use]
    pub fn border_width(&self) -> f32 {
        let token = token_by_name("border-width-100");
        resolve_length_or(token, Theme::Light, Scale::Desktop, 1.0)
    }

    #[must_use]
    pub fn background_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        if self.is_disabled_effective() {
            return if self.is_quiet_effective() {
                [0.0, 0.0, 0.0, 0.0]
            } else {
                resolve_color_or(
                    token_by_name("gray-100"),
                    theme,
                    scale,
                    [0.9, 0.9, 0.9, 1.0],
                )
            };
        }

        if self.is_selected_effective() {
            if self.is_emphasized_effective() {
                return resolve_color_or(
                    token_by_name("accent-background-color-default"),
                    theme,
                    scale,
                    [0.15, 0.45, 0.9, 1.0],
                );
            }
            return resolve_color_or(
                token_by_name("gray-300"),
                theme,
                scale,
                [0.8, 0.8, 0.8, 1.0],
            );
        }

        if self.is_quiet_effective() && !self.hovered && !self.active && !self.focused {
            return [0.0, 0.0, 0.0, 0.0];
        }

        let token_str = if self.active {
            "gray-300"
        } else if self.hovered || self.focused {
            "gray-200"
        } else {
            "gray-100"
        };

        resolve_color_or(
            token_by_name(token_str),
            theme,
            scale,
            [0.95, 0.95, 0.95, 1.0],
        )
    }

    #[must_use]
    pub fn border_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        if self.is_quiet_effective() || self.is_disabled_effective() {
            return [0.0, 0.0, 0.0, 0.0];
        }

        let token_str = if self.active || self.focused || self.hovered {
            "gray-800"
        } else {
            "gray-400"
        };

        resolve_color_or(token_by_name(token_str), theme, scale, [0.6, 0.6, 0.6, 1.0])
    }

    #[must_use]
    pub fn content_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        if self.is_disabled_effective() {
            return resolve_color_or(
                token_by_name("disabled-content-color"),
                theme,
                scale,
                [0.6, 0.6, 0.6, 1.0],
            );
        }

        if self.is_selected_effective() && self.is_emphasized_effective() {
            return resolve_color_or(token_by_name("white"), theme, scale, [1.0, 1.0, 1.0, 1.0]);
        }

        resolve_color_or(
            token_by_name("neutral-content-color-default"),
            theme,
            scale,
            [0.15, 0.15, 0.15, 1.0],
        )
    }

    #[must_use]
    pub const fn accesskit_role(&self) -> Role {
        Role::Button
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActionButtonAction {
    SetHovered(bool),
    SetFocused(bool),
    SetActive(bool),
    ToggleSelected,
    Click,
}

#[derive(Debug, Default, Clone, Copy)]
pub struct ActionButton;

impl Reducer for ActionButton {
    type State = ActionButtonState;
    type Action = ActionButtonAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        if state.is_disabled_effective() {
            return Effect::none();
        }

        match action {
            ActionButtonAction::SetHovered(h) => state.hovered = h,
            ActionButtonAction::SetFocused(f) => state.focused = f,
            ActionButtonAction::SetActive(a) => state.active = a,
            ActionButtonAction::ToggleSelected => {
                state.selected = !state.selected;
                state.options.is_selected = state.selected;
            }
            ActionButtonAction::Click => {}
        }

        Effect::none()
    }
}

impl ActionButtonState {
    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let h = self.height(scale);
        let fs = view::font(Size::from(self.options.size), scale);
        let fg = self.content_color(theme, scale);
        let border = self.border_color(theme, scale);
        let pad = if self.label.is_some() { 12.0 } else { 0.0 };
        let mut v = View::row()
            .height(h)
            .min_width(h)
            .pad_x(pad)
            .gap(8.0)
            .align_center()
            .justify_center()
            .fill(self.background_color(theme, scale))
            .radius(self.corner_radius(scale));
        if border[3] > 0.0 {
            v = v.border(self.border_width(), border);
        }
        if let Some(name) = self.icon {
            v = v.with(View::icon(name, fs * 1.15, fg).target(ActionButtonPart::Icon as u32));
        }
        if let Some(label) = &self.label {
            v = v.with(
                View::text(label.clone(), fs, 700.0, fg).target(ActionButtonPart::Label as u32),
            );
        }
        v
    }
}
