//! `Tags` ウィジェット (SDD `tag` 準拠)。削除できるラベルの並び。
//!
//! `options` (`TagOptions`) は並び全体の大きさと無効を保持する。`label` と `is_removable` は項目 (`TagItem`) が保持する。
//! 高さは `component-height-{75,100,200}` (`S`, `M`, `L`)。`Size::XL` は `L` へ寄せる。
//! 焦点は左右キーで 1 つずつ動き、端で止まる (折り返さない)。無効のとき `SetDisabled` 以外は無視する。

use std::ops::Deref;

use crate::tokens::{Scale, Theme};
use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_design_data::components::{TagOptions, TagSize};
use contixion_icons::IconName;

use crate::common::{Size, token_length};
use crate::view::{self, View};

impl From<Size> for TagSize {
    fn from(size: Size) -> Self {
        match size {
            Size::S => Self::S,
            Size::M => Self::M,
            Size::L | Size::XL => Self::L,
        }
    }
}

impl From<TagSize> for Size {
    fn from(size: TagSize) -> Self {
        match size {
            TagSize::S => Self::S,
            TagSize::M => Self::M,
            TagSize::L => Self::L,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TagItem {
    pub label: String,
    pub deletable: bool,
}

impl TagItem {
    #[must_use]
    pub fn new(label: impl Into<String>, deletable: bool) -> Self {
        Self {
            label: label.into(),
            deletable,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TagsState {
    pub items: Vec<TagItem>,
    options: TagOptions,
    focused: Option<usize>,
    hovered: Option<usize>,
    active: Option<usize>,
}

impl Deref for TagsState {
    type Target = TagOptions;
    fn deref(&self) -> &Self::Target {
        &self.options
    }
}

impl TagsState {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn with_item(mut self, label: impl Into<String>, deletable: bool) -> Self {
        self.items.push(TagItem::new(label, deletable));
        self
    }

    #[must_use]
    pub fn with_size(mut self, size: Size) -> Self {
        self.options.size = size.into();
        self
    }

    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.set_disabled(disabled);
        self
    }

    const fn set_disabled(&mut self, disabled: bool) {
        self.options.is_disabled = disabled;
        if disabled {
            self.focused = None;
            self.hovered = None;
            self.active = None;
        }
    }

    #[must_use]
    pub const fn focused(&self) -> Option<usize> {
        self.focused
    }

    #[must_use]
    pub const fn hovered(&self) -> Option<usize> {
        self.hovered
    }

    #[must_use]
    pub const fn active(&self) -> Option<usize> {
        self.active
    }

    #[must_use]
    pub const fn is_disabled(&self) -> bool {
        self.options.is_disabled
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::List
    }

    /// 添字 `index` の項目を、削除できるときだけ取り除く。焦点は残る項目へ寄せる。
    fn remove(&mut self, index: usize) {
        if !self.items.get(index).is_some_and(|item| item.deletable) {
            return;
        }
        self.items.remove(index);
        let last = self.items.len().checked_sub(1);
        self.focused = match (self.focused, last) {
            (_, None) => None,
            (Some(at), Some(_)) if at > index => Some(at - 1),
            (Some(at), Some(last)) if at == index => Some(index.min(last)),
            (focused, Some(_)) => focused,
        };
    }

    fn height(&self, scale: Scale) -> f32 {
        let (name, fallback) = match self.options.size {
            TagSize::S => ("component-height-75", 24.0),
            TagSize::M => ("component-height-100", 32.0),
            TagSize::L => ("component-height-200", 40.0),
        };
        token_length(name, scale, fallback)
    }

    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let font = view::font(Size::from(self.options.size), scale);
        let color = view::content_color(theme, scale, self.options.is_disabled);
        let radius = token_length("corner-radius-100", scale, 4.0);
        let height = self.height(scale);
        let tag = |index: usize, item: &TagItem| {
            let edge = if self.focused == Some(index) {
                view::token_color("focus-indicator-color", theme, scale)
            } else {
                view::gray(400, theme, scale)
            };
            View::row()
                .height(height)
                .pad_x(8.0)
                .gap(4.0)
                .align_center()
                .fill(view::gray(100, theme, scale))
                .border(1.0, edge)
                .radius(radius)
                .with(View::text(item.label.as_str(), font, 400.0, color))
                .with_all(
                    item.deletable
                        .then(|| View::icon(IconName::Close, font, color)),
                )
        };
        View::row()
            .gap(8.0)
            .align_center()
            .with_all(self.items.iter().enumerate().map(|(i, item)| tag(i, item)))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TagsAction {
    /// 削除できる項目だけ取り除く。範囲外は無視する。
    Remove(usize),
    /// 削除できる項目を末尾へ足す。
    Add(String),
    /// 範囲外は `None` にする。
    SetFocused(Option<usize>),
    /// 範囲外は `None` にする。
    SetHovered(Option<usize>),
    /// 範囲外は `None` にする。
    SetActive(Option<usize>),
    FocusNext,
    FocusPrevious,
    /// 焦点のある項目を、削除できるときだけ取り除く。
    DeleteFocused,
    SetDisabled(bool),
}

#[derive(Debug, Default, Clone, Copy)]
pub struct Tags;

impl Reducer for Tags {
    type State = TagsState;
    type Action = TagsAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        if let TagsAction::SetDisabled(disabled) = action {
            state.set_disabled(disabled);
            return Effect::none();
        }
        if state.options.is_disabled {
            return Effect::none();
        }
        let len = state.items.len();
        match action {
            TagsAction::Remove(index) => state.remove(index),
            TagsAction::Add(label) => state.items.push(TagItem::new(label, true)),
            TagsAction::SetFocused(index) => state.focused = index.filter(|&i| i < len),
            TagsAction::SetHovered(index) => state.hovered = index.filter(|&i| i < len),
            TagsAction::SetActive(index) => state.active = index.filter(|&i| i < len),
            TagsAction::FocusNext => {
                state.focused = len
                    .checked_sub(1)
                    .map(|last| state.focused.map_or(0, |i| (i + 1).min(last)));
            }
            TagsAction::FocusPrevious => {
                state.focused = len
                    .checked_sub(1)
                    .map(|last| state.focused.map_or(last, |i| i.saturating_sub(1)));
            }
            TagsAction::DeleteFocused => {
                if let Some(index) = state.focused {
                    state.remove(index);
                }
            }
            TagsAction::SetDisabled(_) => {}
        }
        Effect::none()
    }
}
