//! `ActionBar` ウィジェット (SDD 準拠)。選択件数と、選択に対する操作を並べる帯。
//!
//! 構成 (SWC 1.12.6 `spectrum-action-bar.css`): `CloseButton`、件数文字、右寄せの操作群。
//! `emphasized` は背景を `informative-background-color-default`、`CloseButton` と件数を白にし、影と枠を省く。
//! 幅は呼び出し側が決める。`flexible = false` のとき親の主軸方向へ伸び、`flexible = true` のとき内容幅になる。
//!
//! 件数文字は `"{count} selected"` (SWC のドキュメント例)。ローカライズは対象外。

use std::ops::{Deref, DerefMut};

use accesskit::Role;
use contixion_core::{Effect, Reducer};
#[allow(unused_imports)]
pub use contixion_design_data::components::{ActionBarOptions, ActionBarPart};
use contixion_tokens::{Scale, Theme, token_by_name};

use crate::close_button::{
    CloseButton, CloseButtonAction, CloseButtonState, CloseButtonStaticColor,
};
use crate::common::{resolve_color_or, resolve_length_or};
use crate::view::{self, View};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActionBarState {
    pub options: ActionBarOptions,
    pub open: bool,
    pub count: usize,
    pub emphasized: bool,
    pub flexible: bool,
    pub close_button: CloseButtonState,
}

impl Deref for ActionBarState {
    type Target = ActionBarOptions;
    fn deref(&self) -> &Self::Target {
        &self.options
    }
}

impl DerefMut for ActionBarState {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.options
    }
}

impl Default for ActionBarState {
    fn default() -> Self {
        Self {
            options: ActionBarOptions::default(),
            open: false,
            count: 0,
            emphasized: false,
            flexible: false,
            close_button: CloseButtonState::default(),
        }
    }
}

impl ActionBarState {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn counter_text(&self) -> String {
        format!("{} selected", self.count)
    }

    #[must_use]
    pub fn height(&self, scale: Scale) -> f32 {
        resolve_length_or(
            token_by_name("action-bar-height"),
            Theme::Light,
            scale,
            56.0,
        )
    }

    #[must_use]
    pub fn minimum_width(&self, scale: Scale) -> f32 {
        resolve_length_or(
            token_by_name("action-bar-minimum-width"),
            Theme::Light,
            scale,
            176.0,
        )
    }

    #[must_use]
    pub fn counter_font_size(&self, scale: Scale) -> f32 {
        resolve_length_or(
            token_by_name("action-bar-counter-font-size"),
            Theme::Light,
            scale,
            14.0,
        )
    }

    #[must_use]
    pub fn counter_top(&self, scale: Scale) -> f32 {
        resolve_length_or(
            token_by_name("action-bar-top-to-item-counter"),
            Theme::Light,
            scale,
            12.0,
        )
    }

    #[must_use]
    pub fn background_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        let is_emp = self.emphasized || self.options.is_emphasized;
        let name = if is_emp {
            "informative-background-color-default"
        } else {
            "background-layer-2-color"
        };
        resolve_color_or(token_by_name(name), theme, scale, [1.0; 4])
    }

    #[must_use]
    pub fn border_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        let is_emp = self.emphasized || self.options.is_emphasized;
        if is_emp {
            return [0.0; 4];
        }
        resolve_color_or(
            token_by_name("action-bar-border-color"),
            theme,
            scale,
            [0.0; 4],
        )
    }

    #[must_use]
    pub fn counter_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        let is_emp = self.emphasized || self.options.is_emphasized;
        let name = if is_emp {
            "white"
        } else {
            "neutral-content-color-default"
        };
        resolve_color_or(token_by_name(name), theme, scale, [0.15, 0.15, 0.15, 1.0])
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::Group
    }

    #[must_use]
    pub const fn accesskit_role(&self) -> Role {
        Role::Group
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActionBarAction {
    Open,
    Close,
    SetCount(usize),
    /// `CloseButtonAction::Click` は `open` を `false` にする。
    CloseButton(CloseButtonAction),
}

#[derive(Debug, Default, Clone, Copy)]
pub struct ActionBar;

impl Reducer for ActionBar {
    type State = ActionBarState;
    type Action = ActionBarAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            ActionBarAction::Open => state.open = true,
            ActionBarAction::Close => state.open = false,
            ActionBarAction::SetCount(count) => state.count = count,
            ActionBarAction::CloseButton(inner) => {
                let _ = CloseButton.reduce(&mut state.close_button, inner);
                if inner == CloseButtonAction::Click && !state.close_button.disabled {
                    state.open = false;
                }
            }
        }
        Effect::none()
    }
}

impl ActionBarState {
    /// `actions` は右寄せで並べる操作群 (通常は `quiet` の `ActionGroup`)。`open = false` のとき空の `View`。\n
    #[must_use]
    pub fn view_with(&self, theme: Theme, scale: Scale, actions: View) -> View {
        if !self.open {
            return View::empty();
        }
        let space = |name: &str, fallback: f32| {
            resolve_length_or(token_by_name(name), Theme::Light, scale, fallback)
        };
        let is_emp = self.emphasized || self.options.is_emphasized;
        let mut close_button = self.close_button.clone();
        close_button.static_color = is_emp.then_some(CloseButtonStaticColor::White);
        let mut bar = View::row()
            .target(ActionBarPart::Container as u32)
            .height(self.height(scale))
            .min_width(self.minimum_width(scale))
            .fill(self.background_color(theme, scale))
            .radius(space("corner-radius-100", 4.0));
        if !is_emp {
            let border = self.border_color(theme, scale);
            if border[3] > 0.0 {
                bar = bar.border(space("border-width-100", 1.0), border);
            }
            bar = bar.shadow(
                view::token_color("drop-shadow-color", theme, scale),
                [space("drop-shadow-x", 0.0), space("drop-shadow-y", 1.0)],
                space("drop-shadow-blur", 6.0),
                0.0,
            );
        }
        let close_side = space("action-bar-close-button-side-margin", 16.0);
        let counter_size = self.counter_font_size(scale);
        let counter_color = self.counter_color(theme, scale);
        let bar = bar
            .pad(close_side, 0.0, 16.0, 0.0)
            .align_center()
            .gap(12.0)
            .with(
                close_button
                    .view(theme, scale)
                    .target(ActionBarPart::CloseButton as u32),
            )
            .with(
                View::text(
                    self.counter_text().as_str(),
                    counter_size,
                    400.0,
                    counter_color,
                )
                .target(ActionBarPart::ItemCounter as u32),
            )
            .with(View::empty().grow(1.0))
            .with(actions.target(ActionBarPart::ActionGroup as u32));
        if self.flexible { bar } else { bar.grow(1.0) }
    }
}
