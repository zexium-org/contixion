//! `TagField` ウィジェット (SDD `tag-field` 準拠)。タグの並びと入力欄を 1 つの欄にまとめる。
//!
//! Enter (`Commit`) は入力を前後の空白で切ってタグへ足し、入力を空にする。空文字と重複は足さない。
//! 入力が空のときの Backspace (`DeleteBackward`) は、末尾のタグを削除できるときだけ取り除く。
//! `style` (`keyword`・`icon`・`thumbnail`・`avatar`) は `Tags` が描く項目に反映しない (`keyword` の描画のみ)。
//! 大きさと無効は `tags` と共有するため、`with_size` と `SetDisabled` でだけ変える。
//! 無効のとき `SetDisabled` 以外は無視する。

use std::ops::Deref;

use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_design_data::components::TagFieldOptions;
use contixion_input::{TextInput, TextInputAction, TextInputState};

use crate::common::{Size, token_length};
use crate::labelled::{Caption, labelled};
use crate::tags::{TagItem, Tags, TagsAction, TagsState};
use crate::tokens::{Scale, Theme};
use crate::view::{self, FieldStyle, View};

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TagFieldState {
    options: TagFieldOptions,
    pub tags: TagsState,
    pub input: TextInputState,
    pub placeholder: String,
    pub label: Option<String>,
    pub description: Option<String>,
    pub hovered: bool,
    pub focused: bool,
}

impl Deref for TagFieldState {
    type Target = TagFieldOptions;

    fn deref(&self) -> &Self::Target {
        &self.options
    }
}

impl TagFieldState {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn with_label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    #[must_use]
    pub fn with_tag(mut self, label: impl Into<String>) -> Self {
        self.tags = self.tags.with_item(label, true);
        self
    }

    #[must_use]
    pub fn with_size(mut self, size: Size) -> Self {
        self.options.size = size.into();
        self.tags = self.tags.with_size(size);
        self
    }

    fn step(&self) -> Size {
        Size::from(self.options.size)
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::TextInput
    }

    /// 欄の最小の高さ (`tag-field-minimum-height-*`)。
    #[must_use]
    pub fn min_height(&self, scale: Scale) -> f32 {
        let step = self.step();
        token_length(
            step.pick([
                "tag-field-minimum-height-small",
                "tag-field-minimum-height-medium",
                "tag-field-minimum-height-large",
                "tag-field-minimum-height-large",
            ]),
            scale,
            step.pick([32.0, 40.0, 48.0, 48.0]),
        )
    }

    /// 欄の既定の幅 (`tag-field-default-width-*`)。
    #[must_use]
    pub fn default_width(&self, scale: Scale) -> f32 {
        let step = self.step();
        token_length(
            step.pick([
                "tag-field-default-width-small",
                "tag-field-default-width-medium",
                "tag-field-default-width-large",
                "tag-field-default-width-large",
            ]),
            scale,
            step.pick([240.0, 300.0, 360.0, 360.0]),
        )
    }

    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let size = self.step();
        let disabled = self.options.is_disabled;
        let style = FieldStyle {
            size,
            height: self.min_height(scale),
            disabled,
            invalid: false,
            quiet: false,
            hovered: self.hovered,
            focused: self.focused,
            pill: false,
        };
        let body = view::field(theme, scale, &style)
            .min_width(token_length("tag-field-minimum-width", scale, 128.0))
            .width(self.default_width(scale))
            .with(self.tags.view(theme, scale))
            .with(view::text_edit(
                &self.input,
                &self.placeholder,
                size,
                disabled,
                self.focused,
                theme,
                scale,
            ));
        labelled(
            &Caption {
                label: self.label.as_deref(),
                hide_label: self.options.hide_label,
                side: false,
                required: false,
                disabled,
                invalid: false,
                size,
                description: self.description.as_deref(),
                error_message: None,
            },
            body,
            theme,
            scale,
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TagFieldAction {
    Input(TextInputAction),
    /// 入力をタグへ足す。
    Commit,
    /// 入力が空なら末尾のタグを取り除き、そうでなければ入力の 1 文字を消す。
    DeleteBackward,
    Tags(TagsAction),
    SetPlaceholder(String),
    SetDisabled(bool),
    SetHovered(bool),
    SetFocused(bool),
}

#[derive(Debug, Default, Clone, Copy)]
pub struct TagField;

impl TagField {
    fn commit(state: &mut TagFieldState) {
        let label = state.input.text.trim().to_owned();
        if label.is_empty() || state.tags.items.iter().any(|tag| tag.label == label) {
            return;
        }
        state.tags.items.push(TagItem::new(label, true));
        state.input.text.clear();
        state.input.anchor = 0;
        state.input.cursor = 0;
        state.input.preedit = None;
        state.input.goal_x = None;
    }
}

contixion_widgets_core::impl_interactive!(TagFieldState, TagField, TagFieldAction {
    set_hovered => SetHovered,
    set_focused => SetFocused,
});

impl Reducer for TagField {
    type State = TagFieldState;
    type Action = TagFieldAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            TagFieldAction::SetDisabled(disabled) => {
                state.options.is_disabled = disabled;
                state.tags = std::mem::take(&mut state.tags).with_disabled(disabled);
            }
            _ if state.options.is_disabled => {}
            TagFieldAction::Input(action) => {
                return TextInput
                    .reduce(&mut state.input, action)
                    .map(TagFieldAction::Input);
            }
            TagFieldAction::Commit => Self::commit(state),
            TagFieldAction::DeleteBackward if state.input.text.is_empty() => {
                if state.tags.items.last().is_some_and(|tag| tag.deletable) {
                    state.tags.items.pop();
                }
            }
            TagFieldAction::DeleteBackward => {
                return TextInput
                    .reduce(&mut state.input, TextInputAction::DeleteBackward)
                    .map(TagFieldAction::Input);
            }
            TagFieldAction::Tags(action) => {
                return Tags
                    .reduce(&mut state.tags, action)
                    .map(TagFieldAction::Tags);
            }
            TagFieldAction::SetPlaceholder(placeholder) => state.placeholder = placeholder,
            TagFieldAction::SetHovered(hovered) => state.hovered = hovered,
            TagFieldAction::SetFocused(focused) => state.focused = focused,
        }
        Effect::none()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn type_text(state: &mut TagFieldState, text: &str) {
        TagField.reduce(
            state,
            TagFieldAction::Input(TextInputAction::Insert(text.to_owned())),
        );
    }

    fn labels(state: &TagFieldState) -> Vec<&str> {
        state
            .tags
            .items
            .iter()
            .map(|tag| tag.label.as_str())
            .collect()
    }

    #[test]
    fn commit_adds_trimmed_tag_and_clears_input() {
        let mut state = TagFieldState::new();
        type_text(&mut state, "  rust ");
        TagField.reduce(&mut state, TagFieldAction::Commit);
        assert_eq!(labels(&state), ["rust"]);
        assert_eq!(state.input.text, "");
    }

    #[test]
    fn commit_ignores_blank_and_duplicate() {
        let mut state = TagFieldState::new().with_tag("rust");
        type_text(&mut state, "   ");
        TagField.reduce(&mut state, TagFieldAction::Commit);
        type_text(&mut state, "rust");
        TagField.reduce(&mut state, TagFieldAction::Commit);
        assert_eq!(labels(&state), ["rust"]);
    }

    #[test]
    fn backspace_on_empty_input_removes_last_tag() {
        let mut state = TagFieldState::new().with_tag("a").with_tag("b");
        TagField.reduce(&mut state, TagFieldAction::DeleteBackward);
        assert_eq!(labels(&state), ["a"]);
    }

    #[test]
    fn backspace_with_input_edits_input_only() {
        let mut state = TagFieldState::new().with_tag("a");
        type_text(&mut state, "xy");
        TagField.reduce(&mut state, TagFieldAction::DeleteBackward);
        assert_eq!(
            (labels(&state), state.input.text.as_str()),
            (vec!["a"], "x")
        );
    }

    #[test]
    fn disabled_ignores_everything_but_enable() {
        let mut state = TagFieldState::new().with_tag("a");
        TagField.reduce(&mut state, TagFieldAction::SetDisabled(true));
        type_text(&mut state, "b");
        TagField.reduce(&mut state, TagFieldAction::Commit);
        TagField.reduce(&mut state, TagFieldAction::DeleteBackward);
        assert_eq!(labels(&state), ["a"]);
        assert_eq!(state.input.text, "");
        TagField.reduce(&mut state, TagFieldAction::SetDisabled(false));
        type_text(&mut state, "b");
        assert_eq!(state.input.text, "b");
    }
}
