//! Search ウィジェット (SDD `search-field` 準拠)。
//!
//! 本文は `input` (`TextInputState`) が持つ。編集状態 (カーソル・選択・変換中の文字) を伴うため、
//! SDD の `value` は使わず `options.value` は常に `None` とする。

use contixion_design_data::components::SearchFieldSize;
use std::ops::{Deref, DerefMut};

use crate::tokens::{Scale, Theme, TokenName};
use accesskit::Role;
use contixion_core::{Effect, Reducer};
pub use contixion_design_data::components::SearchFieldOptions;
use contixion_icons::IconName;
use contixion_input::{TextInput, TextInputAction, TextInputState};

use crate::common::{Size, resolve_length_or};

#[derive(Debug, Clone, PartialEq, Default)]
pub struct SearchState {
    pub options: SearchFieldOptions,
    pub input: TextInputState,
    pub hovered: bool,
    pub focused: bool,
    pub active: bool,
}

impl Deref for SearchState {
    type Target = SearchFieldOptions;

    fn deref(&self) -> &Self::Target {
        &self.options
    }
}

impl DerefMut for SearchState {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.options
    }
}

impl SearchState {
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            input: TextInputState::with_text(text),
            ..Self::default()
        }
    }

    /// 先頭のアイコン。未設定なら虫眼鏡 (`IconName::Search`) を出す。
    /// アイコンは `options.icon` が唯一の保持先である。
    #[must_use]
    pub const fn with_icon(mut self, icon: IconName) -> Self {
        self.options.icon = Some(icon);
        self
    }

    #[must_use]
    pub fn with_options(mut self, options: SearchFieldOptions) -> Self {
        self.options = options;
        self
    }

    #[must_use]
    pub fn with_text(mut self, text: impl Into<String>) -> Self {
        self.input = TextInputState::with_text(text);
        self
    }

    #[must_use]
    pub fn with_label(mut self, label: impl Into<String>) -> Self {
        self.options.label = Some(label.into());
        self
    }

    #[must_use]
    pub fn with_placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.options.placeholder = Some(placeholder.into());
        self
    }

    #[must_use]
    pub fn with_help_text(mut self, help_text: impl Into<String>) -> Self {
        self.options.help_text = Some(help_text.into());
        self
    }

    #[must_use]
    pub const fn with_hidden_label(mut self, hidden: bool) -> Self {
        self.options.hide_label = hidden;
        self
    }

    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.options.is_disabled = disabled;
        self
    }

    #[must_use]
    pub fn with_size(mut self, size: impl Into<SearchFieldSize>) -> Self {
        self.options.size = size.into();
        self
    }

    #[must_use]
    pub const fn with_width(mut self, width: f64) -> Self {
        self.options.width = Some(width);
        self
    }

    fn step(&self) -> Size {
        Size::from(self.options.size)
    }

    #[must_use]
    pub fn height(&self, scale: Scale) -> f32 {
        let step = self.step();
        let token = step.pick([
            TokenName::ComponentHeight75,
            TokenName::ComponentHeight100,
            TokenName::ComponentHeight200,
            TokenName::ComponentHeight300,
        ]);
        resolve_length_or(
            Some(token),
            Theme::Light,
            scale,
            step.pick([24.0, 32.0, 40.0, 48.0]),
        )
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::Search
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SearchAction {
    Input(TextInputAction),
    Clear,
    SetText(String),
    SetPlaceholder(String),
    SetHovered(bool),
    SetFocused(bool),
    SetActive(bool),
    SetDisabled(bool),
}

#[derive(Debug, Default, Clone, Copy)]
pub struct Search;

contixion_widgets_core::impl_interactive!(SearchState, Search, SearchAction {
    set_hovered => SetHovered,
    set_active => SetActive,
    set_focused => SetFocused,
});

impl Reducer for Search {
    type State = SearchState;
    type Action = SearchAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        if state.is_disabled && !matches!(action, SearchAction::SetDisabled(_)) {
            return Effect::none();
        }
        match action {
            SearchAction::Input(input_act) => {
                let eff = TextInput.reduce(&mut state.input, input_act);
                eff.map(SearchAction::Input)
            }
            SearchAction::Clear => {
                state.input.text.clear();
                state.input.anchor = 0;
                state.input.cursor = 0;
                state.input.preedit = None;
                Effect::none()
            }
            SearchAction::SetText(text) => {
                let len = text.len();
                state.input.text = text;
                state.input.anchor = len;
                state.input.cursor = len;
                state.input.preedit = None;
                Effect::none()
            }
            SearchAction::SetPlaceholder(placeholder) => {
                state.options.placeholder = Some(placeholder);
                Effect::none()
            }
            SearchAction::SetHovered(h) => {
                state.hovered = h;
                Effect::none()
            }
            SearchAction::SetFocused(f) => {
                state.focused = f;
                Effect::none()
            }
            SearchAction::SetActive(active) => {
                state.active = active;
                Effect::none()
            }
            SearchAction::SetDisabled(disabled) => {
                state.options.is_disabled = disabled;
                Effect::none()
            }
        }
    }
}

use crate::infield_button::InfieldButtonState;
use crate::view::{self, View};

impl SearchState {
    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let step = self.step();
        let style = view::FieldStyle {
            size: step,
            height: self.height(scale),
            disabled: self.is_disabled,
            hovered: self.hovered || self.active,
            focused: self.focused,
            pill: true,
            ..view::FieldStyle::default()
        };
        let fs = view::font(step, scale);
        let subdued = view::subdued_color(theme, scale);
        let mut v = view::field(theme, scale, &style)
            .with(View::icon(
                self.options.icon.unwrap_or(IconName::Search),
                fs * 1.2,
                subdued,
            ))
            .with(view::text_edit(
                &self.input,
                self.placeholder.as_deref().unwrap_or_default(),
                step,
                self.is_disabled,
                self.focused,
                theme,
                scale,
            ));
        if !self.input.text.is_empty() && !self.is_disabled {
            v = v.with(
                InfieldButtonState::clear()
                    .with_size(step)
                    .field_view(theme, scale),
            );
        }
        v
    }

    /// 欄の根から本文までの前順距離。先頭の虫眼鏡 (1 節点) の次。
    #[must_use]
    pub const fn text_node() -> usize {
        2
    }

    /// 欄の根からキャレットまでの前順距離。
    #[must_use]
    pub fn caret_node(&self) -> Option<usize> {
        view::caret_offset(&self.input).map(|offset| Self::text_node() + offset)
    }
}
