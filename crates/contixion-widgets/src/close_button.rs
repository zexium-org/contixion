//! `CloseButton` ウィジェット (SDD 準拠)。円形の閉じるボタン。
//!
//! 寸法: 直径と角丸は `component-height-{75,100,200,300}`、
//! 十字の箱は `cross-icon-size-{200,300,400,500}` (SDD recipe の close-button.icon.size)。
//! 背景は操作がないとき透明で、hover・down・keyboard-focus は `gray-200`。
//! `close-button-*` 名のトークンは SDD に存在しない (F11)。

use contixion_design_data::components::CloseButtonSize;
use std::ops::{Deref, DerefMut};

use crate::tokens::{Scale, Theme, TokenName, token_by_name};
use accesskit::Role;
use contixion_core::{Effect, Reducer};
pub use contixion_design_data::components::CloseButtonStaticColor;
use contixion_design_data::components::{
    CloseButtonOptions, CloseButtonPart, CloseButtonState as SddCloseButtonState,
};
use contixion_icons::IconName;

use crate::common::{Size, resolve_color_or, resolve_length_or};
use crate::view::View;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CloseButtonState {
    pub options: CloseButtonOptions,
    pub hovered: bool,
    pub focused: bool,
    pub active: bool,
}

impl Deref for CloseButtonState {
    type Target = CloseButtonOptions;
    fn deref(&self) -> &Self::Target {
        &self.options
    }
}

impl DerefMut for CloseButtonState {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.options
    }
}

impl CloseButtonState {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn with_options(mut self, options: CloseButtonOptions) -> Self {
        self.options = options;
        self
    }

    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.options.is_disabled = disabled;
        self
    }

    #[must_use]
    pub fn with_size(mut self, size: impl Into<CloseButtonSize>) -> Self {
        self.options.size = size.into();
        self
    }

    #[must_use]
    pub const fn with_static_color(mut self, static_color: CloseButtonStaticColor) -> Self {
        self.options.static_color = Some(static_color);
        self
    }

    #[must_use]
    pub fn active_states(&self) -> Vec<SddCloseButtonState> {
        let mut states = Vec::new();
        if self.active {
            states.push(SddCloseButtonState::Down);
        }
        if self.focused {
            states.push(SddCloseButtonState::KeyboardFocus);
        }
        if self.hovered {
            states.push(SddCloseButtonState::Hover);
        }
        states
    }

    /// 直径。角丸も同じ値で、円になる。
    #[must_use]
    pub fn diameter(&self, scale: Scale) -> f32 {
        let token = Size::from(self.size).pick([
            TokenName::ComponentHeight75,
            TokenName::ComponentHeight100,
            TokenName::ComponentHeight200,
            TokenName::ComponentHeight300,
        ]);
        resolve_length_or(Some(token), Theme::Light, scale, 32.0)
    }

    /// 見える十字の大きさ。
    #[must_use]
    pub fn icon_size(&self, scale: Scale) -> f32 {
        let token = Size::from(self.size).pick([
            TokenName::CrossIconSize200,
            TokenName::CrossIconSize300,
            TokenName::CrossIconSize400,
            TokenName::CrossIconSize500,
        ]);
        resolve_length_or(Some(token), Theme::Light, scale, 12.0)
    }

    /// 背景。操作がないときと無効は透明。
    #[must_use]
    pub fn background_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        if self.is_disabled || !(self.active || self.focused || self.hovered) {
            return [0.0; 4];
        }
        resolve_color_or(token_by_name("gray-200"), theme, scale, [0.0; 4])
    }

    #[must_use]
    pub fn icon_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        let name = match (self.static_color, self.is_disabled) {
            (None, true) => "disabled-content-color",
            (Some(CloseButtonStaticColor::White), true) => "disabled-static-white-content-color",
            (Some(CloseButtonStaticColor::Black), true) => "disabled-static-black-content-color",
            (Some(CloseButtonStaticColor::White), false) => "white",
            (Some(CloseButtonStaticColor::Black), false) => "black",
            (None, false) if self.active => "neutral-content-color-down",
            (None, false) if self.focused => "neutral-content-color-key-focus",
            (None, false) if self.hovered => "neutral-content-color-hover",
            (None, false) => "neutral-content-color-default",
        };
        resolve_color_or(token_by_name(name), theme, scale, [0.15, 0.15, 0.15, 1.0])
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::Button
    }

    #[must_use]
    pub const fn accesskit_role(&self) -> Role {
        Role::Button
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CloseButtonAction {
    SetHovered(bool),
    SetFocused(bool),
    SetActive(bool),
    Click,
}

#[derive(Debug, Default, Clone, Copy)]
pub struct CloseButton;

contixion_widgets_core::impl_interactive!(CloseButtonState, CloseButton, CloseButtonAction {
    set_hovered => SetHovered,
    set_active => SetActive,
    set_focused => SetFocused,
});

impl Reducer for CloseButton {
    type State = CloseButtonState;
    type Action = CloseButtonAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        if state.is_disabled {
            return Effect::none();
        }
        match action {
            CloseButtonAction::SetHovered(hovered) => state.hovered = hovered,
            CloseButtonAction::SetFocused(focused) => state.focused = focused,
            CloseButtonAction::SetActive(active) => state.active = active,
            CloseButtonAction::Click => {}
        }
        Effect::none()
    }
}

impl CloseButtonState {
    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let diameter = self.diameter(scale);
        View::row()
            .target(CloseButtonPart::Container as u32)
            .size(diameter, diameter)
            .radius(diameter)
            .fill(self.background_color(theme, scale))
            .align_center()
            .justify_center()
            .with(
                View::icon(
                    IconName::Close,
                    self.icon_size(scale),
                    self.icon_color(theme, scale),
                )
                .target(CloseButtonPart::Icon as u32),
            )
    }
}
