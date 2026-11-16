//! Switch ウィジェット (SWC 準拠)。

use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_tokens::{Scale, Theme, TokenName};

use crate::common::{Size, resolve_color_or, resolve_length_or};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SwitchState {
    pub label: String,
    pub size: Size,
    pub checked: bool,
    pub disabled: bool,
    pub emphasized: bool,
    pub hovered: bool,
    pub focused: bool,
}

impl Default for SwitchState {
    fn default() -> Self {
        Self {
            label: String::new(),
            size: Size::M,
            checked: false,
            disabled: false,
            emphasized: false,
            hovered: false,
            focused: false,
        }
    }
}

impl SwitchState {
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
    pub fn control_width(&self, scale: Scale) -> f32 {
        let tok = match self.size {
            Size::S => TokenName::SwitchControlWidthSmall,
            Size::M => TokenName::SwitchControlWidthMedium,
            Size::L => TokenName::SwitchControlWidthLarge,
            Size::XL => TokenName::SwitchControlWidthExtraLarge,
        };
        resolve_length_or(
            Some(tok),
            Theme::Light,
            scale,
            match self.size {
                Size::S => 22.0,
                Size::M => 26.0,
                Size::L => 30.0,
                Size::XL => 34.0,
            },
        )
    }

    #[must_use]
    pub fn control_height(&self, scale: Scale) -> f32 {
        let tok = match self.size {
            Size::S => TokenName::SwitchControlHeightSmall,
            Size::M => TokenName::SwitchControlHeightMedium,
            Size::L => TokenName::SwitchControlHeightLarge,
            Size::XL => TokenName::SwitchControlHeightExtraLarge,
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

    #[must_use]
    pub(crate) fn label_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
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
    pub(crate) fn track_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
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
            self.label_color(theme, scale)
        }
    }

    /// 選択状態のつまみの色。強調の塗りは白、中立の塗りは反転色。
    #[must_use]
    pub(crate) fn thumb_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        if self.emphasized && !self.disabled {
            view::white(theme, scale)
        } else {
            view::inverse_color(theme, scale)
        }
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::Switch
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SwitchAction {
    Toggle,
    SetChecked(bool),
    Hover(bool),
    Focus(bool),
    SetDisabled(bool),
}

#[derive(Debug, Default, Clone, Copy)]
pub struct Switch;

impl Reducer for Switch {
    type State = SwitchState;
    type Action = SwitchAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        if state.disabled {
            return Effect::none();
        }
        match action {
            SwitchAction::Toggle => {
                state.checked = !state.checked;
            }
            SwitchAction::SetChecked(c) => {
                state.checked = c;
            }
            SwitchAction::Hover(h) => {
                state.hovered = h;
            }
            SwitchAction::Focus(f) => {
                state.focused = f;
            }
            SwitchAction::SetDisabled(d) => {
                state.disabled = d;
            }
        }
        Effect::none()
    }
}

use crate::view::{self, View};

impl SwitchState {
    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let (w, h) = (self.control_width(scale), self.control_height(scale));
        let thumb = h - 4.0;
        let edge = (h - thumb) / 2.0;
        let off = if self.disabled {
            view::gray(300, theme, scale)
        } else {
            view::gray(800, theme, scale)
        };
        let track = View::row().size(w, h).radius(h / 2.0).align_center();
        let track = if self.checked {
            track
                .fill(self.track_color(theme, scale))
                .pad_x(edge)
                .justify_end()
                .with(view::disc(thumb, self.thumb_color(theme, scale)))
        } else {
            track
                .border(2.0, off)
                .pad_x(edge - 2.0)
                .with(view::disc(thumb, off))
        };
        View::row()
            .min_height(self.min_height(scale))
            .gap(8.0)
            .align_center()
            .with(track)
            .with(View::text(
                self.label.clone(),
                view::font(self.size, scale),
                400.0,
                self.label_color(theme, scale),
            ))
    }
}
