//! `CloseButton` ウィジェット (SWC)。円形の閉じるボタン。
//!
//! 寸法 (SWC 1.12.6 `spectrum-close-button.css`): 直径と角丸は `component-height-{75,100,200,300}`、
//! アイコンは `cross-icon-size-{75,100,200,300}`。背景は常に透明で、アイコン色だけが状態で変わる。
//! `close-button-*` 名のトークンは tokens 15.6.0 に存在しない (F11)。
//!
//! アイコンは `IconsUi` の取り込み (T-I8) が未完のため、`IconsWorkflow` の `Close` で代用する。

use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_icons::IconName;
use contixion_tokens::{Scale, Theme, TokenName, token_by_name};

use crate::button::ButtonStaticColor;
use crate::common::{Size, resolve_color_or, resolve_length_or};
use crate::view::View;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CloseButtonState {
    pub size: Size,
    pub static_color: Option<ButtonStaticColor>,
    pub disabled: bool,
    pub hovered: bool,
    pub focused: bool,
    pub active: bool,
}

impl CloseButtonState {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// 直径。角丸も同じ値で、円になる。
    #[must_use]
    pub fn diameter(&self, scale: Scale) -> f32 {
        let token = match self.size {
            Size::S => TokenName::ComponentHeight75,
            Size::M => TokenName::ComponentHeight100,
            Size::L => TokenName::ComponentHeight200,
            Size::XL => TokenName::ComponentHeight300,
        };
        resolve_length_or(Some(token), Theme::Light, scale, 32.0)
    }

    #[must_use]
    pub fn icon_size(&self, scale: Scale) -> f32 {
        let (name, fallback) = match self.size {
            Size::S => ("cross-icon-size-75", 8.0),
            Size::M => ("cross-icon-size-100", 8.0),
            Size::L => ("cross-icon-size-200", 10.0),
            Size::XL => ("cross-icon-size-300", 12.0),
        };
        resolve_length_or(token_by_name(name), Theme::Light, scale, fallback)
    }

    #[must_use]
    pub fn icon_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        let name = match (self.static_color, self.disabled) {
            (None, true) => "disabled-content-color",
            (Some(ButtonStaticColor::White), true) => "disabled-static-white-content-color",
            (Some(ButtonStaticColor::Black), true) => "disabled-static-black-content-color",
            (Some(ButtonStaticColor::White), false) => "white",
            (Some(ButtonStaticColor::Black), false) => "black",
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

impl Reducer for CloseButton {
    type State = CloseButtonState;
    type Action = CloseButtonAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        if state.disabled {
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
            .size(diameter, diameter)
            .radius(diameter)
            .align_center()
            .justify_center()
            .with(View::icon(
                IconName::Close,
                self.icon_size(scale),
                self.icon_color(theme, scale),
            ))
    }
}
