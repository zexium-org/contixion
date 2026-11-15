//! Search ウィジェット (SWC 準拠)。

use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_platform::text_input::{TextInput, TextInputAction, TextInputState};
use contixion_tokens::{Scale, Theme, TokenName};

use crate::common::{Size, resolve_color_or, resolve_length_or};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchState {
    pub input: TextInputState,
    pub placeholder: String,
    pub size: Size,
    pub disabled: bool,
    pub hovered: bool,
    pub focused: bool,
}

impl Default for SearchState {
    fn default() -> Self {
        Self {
            input: TextInputState::default(),
            placeholder: String::new(),
            size: Size::M,
            disabled: false,
            hovered: false,
            focused: false,
        }
    }
}

impl SearchState {
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        let text = text.into();
        let len = text.len();
        Self {
            input: TextInputState {
                text,
                anchor: len,
                cursor: len,
                preedit: None,
                ime_enabled: false,
            },
            ..Self::default()
        }
    }

    #[must_use]
    pub fn height(&self, scale: Scale) -> f32 {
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
    pub fn text_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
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
    Hover(bool),
    Focus(bool),
    SetDisabled(bool),
}

#[derive(Debug, Default, Clone, Copy)]
pub struct Search;

impl Reducer for Search {
    type State = SearchState;
    type Action = SearchAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        if state.disabled && !matches!(action, SearchAction::SetDisabled(_)) {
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
            SearchAction::SetPlaceholder(p) => {
                state.placeholder = p;
                Effect::none()
            }
            SearchAction::Hover(h) => {
                state.hovered = h;
                Effect::none()
            }
            SearchAction::Focus(f) => {
                state.focused = f;
                Effect::none()
            }
            SearchAction::SetDisabled(d) => {
                state.disabled = d;
                Effect::none()
            }
        }
    }
}

use crate::view::{self, View};

impl SearchState {
    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let style = view::FieldStyle {
            size: self.size,
            height: self.height(scale),
            disabled: self.disabled,
            hovered: self.hovered,
            focused: self.focused,
            pill: true,
            ..view::FieldStyle::default()
        };
        let fs = view::font(self.size, scale);
        let subdued = view::subdued_color(theme, scale);
        let mut v = view::field(theme, scale, &style)
            .with(view::glyph(fs * 1.2, subdued))
            .with(
                view::field_text(
                    &self.input.text,
                    &self.placeholder,
                    self.size,
                    self.disabled,
                    theme,
                    scale,
                )
                .grow(1.0),
            );
        if !self.input.text.is_empty() && !self.disabled {
            v = v.with(View::text("\u{00D7}", fs * 1.2, 400.0, subdued));
        }
        v
    }
}
