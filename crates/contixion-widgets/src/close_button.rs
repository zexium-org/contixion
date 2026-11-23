//! `CloseButton` ウィジェット (SDD 準拠)。円形の閉じるボタン。
//!
//! 寸法 (SWC 1.12.6 `spectrum-close-button.css`): 直径と角丸は `component-height-{75,100,200,300}`、
//! 十字の大きさは `cross-icon-size-{75,100,200,300}`。背景は常に透明で、アイコン色だけが状態で変わる。
//! `close-button-*` 名のトークンは tokens 15.6.0 に存在しない (F11)。
//!
//! アイコンは `IconsWorkflow` の `Close`。SWC の十字 (UI アイコン) は図形が箱いっぱいに広がるが、`Close` は
//! 20 px の箱の中央 `GLYPH_EXTENT` (path の外接幅 12.54 / 20) にだけ描かれる。そのため、十字の大きさを
//! `GLYPH_EXTENT` で割った箱でアイコンを描き、見える十字の大きさをトークンに一致させる。

use std::ops::{Deref, DerefMut};

use accesskit::Role;
use contixion_core::{Effect, Reducer};
pub use contixion_design_data::components::CloseButtonStaticColor;
use contixion_design_data::components::{
    CloseButtonOptions, CloseButtonPart, CloseButtonSize, CloseButtonState as SddCloseButtonState,
};
use contixion_icons::IconName;
use contixion_tokens::{Scale, Theme, TokenName, token_by_name};

use crate::common::{Size, resolve_color_or, resolve_length_or};
use crate::view::View;

impl From<Size> for CloseButtonSize {
    fn from(s: Size) -> Self {
        match s {
            Size::S => Self::S,
            Size::M => Self::M,
            Size::L => Self::L,
            Size::XL => Self::Xl,
        }
    }
}

impl From<CloseButtonSize> for Size {
    fn from(s: CloseButtonSize) -> Self {
        match s {
            CloseButtonSize::S => Self::S,
            CloseButtonSize::M => Self::M,
            CloseButtonSize::L => Self::L,
            CloseButtonSize::Xl => Self::XL,
        }
    }
}

/// `Close.svg` の十字の外接幅を `viewBox` の幅 (20) で割った値。
const GLYPH_EXTENT: f32 = 12.54 / 20.0;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CloseButtonState {
    pub options: CloseButtonOptions,
    pub size: Size,
    pub static_color: Option<CloseButtonStaticColor>,
    pub disabled: bool,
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

impl Default for CloseButtonState {
    fn default() -> Self {
        Self {
            options: CloseButtonOptions::default(),
            size: Size::M,
            static_color: None,
            disabled: false,
            hovered: false,
            focused: false,
            active: false,
        }
    }
}

impl CloseButtonState {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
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
        let token = match self.size {
            Size::S => TokenName::ComponentHeight75,
            Size::M => TokenName::ComponentHeight100,
            Size::L => TokenName::ComponentHeight200,
            Size::XL => TokenName::ComponentHeight300,
        };
        resolve_length_or(Some(token), Theme::Light, scale, 32.0)
    }

    /// 見える十字の大きさ。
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
        let name = match (self.static_color, self.disabled || self.options.is_disabled) {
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

impl Reducer for CloseButton {
    type State = CloseButtonState;
    type Action = CloseButtonAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        if state.disabled || state.options.is_disabled {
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
            .align_center()
            .justify_center()
            .with(
                View::icon(
                    IconName::Close,
                    self.icon_size(scale) / GLYPH_EXTENT,
                    self.icon_color(theme, scale),
                )
                .target(CloseButtonPart::Icon as u32),
            )
    }
}
