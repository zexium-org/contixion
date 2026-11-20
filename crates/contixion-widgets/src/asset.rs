//! `Asset` ウィジェット (SWC)。ファイルまたはフォルダのアイコンと名前。
//!
//! アイコンの大きさ 48 px は tokens にない (D7)。選択中は `informative-subtle-background-color-default`
//! を背景に敷く。

use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_icons::IconName;
use contixion_tokens::{Scale, Theme};

use crate::common::{Size, token_length};
use crate::view::{self, View};

const ICON_SIZE: f32 = 48.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AssetKind {
    #[default]
    File,
    Folder,
}

impl AssetKind {
    const fn icon(self) -> IconName {
        match self {
            Self::File => IconName::File,
            Self::Folder => IconName::Folder,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssetState {
    pub label: String,
    pub kind: AssetKind,
    selected: bool,
}

impl AssetState {
    #[must_use]
    pub fn new(label: impl Into<String>, kind: AssetKind) -> Self {
        Self {
            label: label.into(),
            kind,
            selected: false,
        }
    }

    #[must_use]
    pub const fn with_selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    #[must_use]
    pub const fn is_selected(&self) -> bool {
        self.selected
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::Group
    }

    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let color = view::content_color(theme, scale, false);
        let fill = if self.selected {
            view::token_color("informative-subtle-background-color-default", theme, scale)
        } else {
            view::CLEAR
        };
        View::column()
            .pad_all(8.0)
            .gap(4.0)
            .align_center()
            .fill(fill)
            .radius(token_length("corner-radius-100", scale, 4.0))
            .with(View::icon(self.kind.icon(), ICON_SIZE, color))
            .with(View::text(
                self.label.as_str(),
                view::font(Size::M, scale),
                400.0,
                color,
            ))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssetAction {
    SetSelected(bool),
    Toggle,
}

#[derive(Debug, Default, Clone, Copy)]
pub struct Asset;

impl Reducer for Asset {
    type State = AssetState;
    type Action = AssetAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            AssetAction::SetSelected(selected) => state.selected = selected,
            AssetAction::Toggle => state.selected = !state.selected,
        }
        Effect::none()
    }
}
