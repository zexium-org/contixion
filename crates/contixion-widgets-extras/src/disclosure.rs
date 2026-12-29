//! `Disclosure` ウィジェット (S2)。見出しの矢印で内容を開閉する。`Accordion` の 1 項目に相当する。
//!
//! 無効のとき `Toggle` と `Open` は無視する。`Close` と `SetDisabled` は常に効く。

use crate::tokens::{Scale, Theme};
use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_icons::IconName;

use crate::common::Size;
use crate::view::{self, View};

#[derive(Debug, Clone, PartialEq)]
pub struct DisclosureState {
    pub title: String,
    pub content: String,
    pub size: Size,
    /// 見出しの色。`None` はテーマの本文色。
    pub color: Option<[f32; 4]>,
    open: bool,
    disabled: bool,
}

impl DisclosureState {
    #[must_use]
    pub fn new(title: impl Into<String>, content: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            content: content.into(),
            size: Size::M,
            color: None,
            open: false,
            disabled: false,
        }
    }

    #[must_use]
    pub const fn with_open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    #[must_use]
    pub const fn with_size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    #[must_use]
    pub const fn is_open(&self) -> bool {
        self.open
    }

    #[must_use]
    pub const fn is_disabled(&self) -> bool {
        self.disabled
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::DisclosureTriangle
    }

    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let font = view::font(self.size, scale);
        let color = self
            .color
            .unwrap_or_else(|| view::content_color(theme, scale, self.disabled));
        let arrow = if self.open {
            IconName::ChevronDown
        } else {
            IconName::ChevronRight
        };
        let icon_size = font * 1.2;
        let header = View::row()
            .gap(8.0)
            .align_center()
            .with(View::icon(arrow, icon_size, color))
            .with(View::text(self.title.as_str(), font, 700.0, color));
        View::column()
            .gap(4.0)
            .with(header)
            .with_all((self.open && !self.content.is_empty()).then(|| {
                View::text(self.content.as_str(), font, 400.0, color).margin(
                    icon_size + 8.0,
                    0.0,
                    0.0,
                    0.0,
                )
            }))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DisclosureAction {
    Toggle,
    Open,
    Close,
    SetDisabled(bool),
}

#[derive(Debug, Default, Clone, Copy)]
pub struct Disclosure;

impl Reducer for Disclosure {
    type State = DisclosureState;
    type Action = DisclosureAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            DisclosureAction::SetDisabled(disabled) => state.disabled = disabled,
            DisclosureAction::Close => state.open = false,
            _ if state.disabled => {}
            DisclosureAction::Toggle => state.open = !state.open,
            DisclosureAction::Open => state.open = true,
        }
        Effect::none()
    }
}
