//! `TagField` ウィジェット (SDD `tag-field` 準拠)。タグの並びと入力欄を 1 つの欄にまとめる。
//!
//! Enter (`Commit`) は入力を前後の空白で切ってタグへ足し、入力を空にする。空文字と重複は足さない。
//! 入力が空のときの Backspace (`DeleteBackward`) は、末尾のタグを削除できるときだけ取り除く。
//! `style` (`keyword`・`icon`・`thumbnail`・`avatar`) は `Tags` が描く項目に反映しない (`keyword` の描画のみ)。
//! 大きさと無効は `tags` と共有するため、`with_size` と `SetDisabled` でだけ変える。
//! 無効のとき `SetDisabled` 以外は無視する。
//!
//! 候補 (`suggestions`) は SDD の `combo-box` 合成に対応する。欄の役割は `combobox` で、`open` が
//! `aria-expanded` に対応する。入力 (`Input`) と `NavigateNext` は閉じていれば候補を開き、`Dismiss` は閉じる。
//! 候補の移動は端で止まる。候補を選ぶとタグへ足して入力を空にし、閉じる。

use std::ops::Deref;

use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_design_data::components::TagFieldOptions;
use contixion_input::{Key, TextInput, TextInputAction, TextInputState};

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
    /// 候補が開いているか。
    pub open: bool,
    /// 候補の文言。絞り込みはホストが行い、ここは表示と選択だけを持つ。
    pub suggestions: Vec<String>,
    /// 指している候補。
    pub focused_suggestion: Option<usize>,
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

    /// SDD の欄の役割は `combobox`。
    #[must_use]
    pub const fn role(&self) -> Role {
        Role::ComboBox
    }

    /// `aria-expanded` に対応する候補の開閉状態。
    #[must_use]
    pub const fn aria_expanded(&self) -> bool {
        self.open
    }

    #[must_use]
    pub fn with_suggestion(mut self, label: impl Into<String>) -> Self {
        self.suggestions.push(label.into());
        self
    }

    /// 候補へ 1 つ移る。端では止まる (SDD `traversal.wrap` は偽)。
    fn step_suggestion(&mut self, forward: bool) {
        let count = self.suggestions.len();
        if count == 0 {
            self.focused_suggestion = None;
            return;
        }
        self.focused_suggestion = Some(match (forward, self.focused_suggestion) {
            (true, Some(index)) => index.saturating_add(1).min(count - 1),
            (true, None) => 0,
            (false, Some(index)) => index.saturating_sub(1),
            (false, None) => count - 1,
        });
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
        let labelled = labelled(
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
        );
        if !self.open || self.suggestions.is_empty() {
            return labelled;
        }
        // 開いている候補を欄の下に組む。浮かせる配置はホストの層が行う。
        let rows = self.suggestions.iter().enumerate().map(|(index, label)| {
            let row = View::row()
                .pad_x(12.0)
                .min_height(self.min_height(scale))
                .align_center()
                .with(View::text(
                    label.clone(),
                    view::font(size, scale),
                    400.0,
                    view::content_color(theme, scale, disabled),
                ));
            if self.focused_suggestion == Some(index) {
                row.fill(view::token_color(
                    "menu-item-background-color-hover",
                    theme,
                    scale,
                ))
            } else {
                row
            }
        });
        View::column()
            .gap(4.0)
            .with(labelled)
            .with(view::surface(theme, scale).pad_y(4.0).with_all(rows))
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
    /// 候補を閉じる要求 (`Escape` など)。開いているときだけ閉じる。
    Dismiss,
    /// 次の候補へ移る。閉じていれば開く。
    NavigateNext,
    /// 前の候補へ移る。閉じているときは何もしない (SDD に開く遷移がない)。
    NavigatePrevious,
    /// `index` の候補をタグへ足して閉じる。重複は足さない。
    SelectSuggestion(usize),
    /// `ArrowDown` / `ArrowUp` は候補の移動、`Escape` は `Dismiss`、`Enter` は候補の選択か `Commit`。
    Key(Key),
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
        state.open = false;
        state.focused_suggestion = None;
    }

    fn select_suggestion(state: &mut TagFieldState, index: usize) {
        let Some(label) = state.suggestions.get(index).cloned() else {
            return;
        };
        if !state.tags.items.iter().any(|tag| tag.label == label) {
            state.tags.items.push(TagItem::new(label, true));
        }
        state.input.text.clear();
        state.input.anchor = 0;
        state.input.cursor = 0;
        state.input.preedit = None;
        state.input.goal_x = None;
        state.open = false;
        state.focused_suggestion = None;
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
                if disabled {
                    state.open = false;
                    state.focused_suggestion = None;
                }
                state.tags = std::mem::take(&mut state.tags).with_disabled(disabled);
            }
            _ if state.options.is_disabled => {}
            TagFieldAction::Input(action) => {
                // SDD: 入力で候補を開く (閉じていて有効なとき)。
                state.open = true;
                return TextInput
                    .reduce(&mut state.input, action)
                    .map(TagFieldAction::Input);
            }
            TagFieldAction::Dismiss => {
                state.open = false;
                state.focused_suggestion = None;
            }
            TagFieldAction::NavigateNext => {
                if state.open {
                    state.step_suggestion(true);
                } else {
                    state.open = true;
                }
            }
            TagFieldAction::NavigatePrevious => {
                if state.open {
                    state.step_suggestion(false);
                }
            }
            TagFieldAction::SelectSuggestion(index) => Self::select_suggestion(state, index),
            TagFieldAction::Key(key) => match key {
                Key::ArrowDown => {
                    return TagField.reduce(state, TagFieldAction::NavigateNext);
                }
                Key::ArrowUp => {
                    return TagField.reduce(state, TagFieldAction::NavigatePrevious);
                }
                Key::Escape => {
                    return TagField.reduce(state, TagFieldAction::Dismiss);
                }
                Key::Enter => match (state.open, state.focused_suggestion) {
                    (true, Some(index)) => Self::select_suggestion(state, index),
                    _ => Self::commit(state),
                },
                _ => {}
            },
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

    #[test]
    fn input_opens_suggestions_and_dismiss_closes() {
        let mut state = TagFieldState::new().with_suggestion("rust");
        assert_eq!(state.role(), Role::ComboBox);
        type_text(&mut state, "r");
        assert!(state.open && state.aria_expanded());
        TagField.reduce(&mut state, TagFieldAction::Dismiss);
        assert!(!state.open);
    }

    #[test]
    fn navigate_opens_then_moves_without_wrapping() {
        let mut state = TagFieldState::new()
            .with_suggestion("a")
            .with_suggestion("b");
        TagField.reduce(&mut state, TagFieldAction::NavigatePrevious);
        assert!(!state.open);
        TagField.reduce(&mut state, TagFieldAction::NavigateNext);
        assert!(state.open);
        TagField.reduce(&mut state, TagFieldAction::NavigateNext);
        assert_eq!(state.focused_suggestion, Some(0));
        TagField.reduce(&mut state, TagFieldAction::Key(Key::ArrowDown));
        TagField.reduce(&mut state, TagFieldAction::Key(Key::ArrowDown));
        assert_eq!(state.focused_suggestion, Some(1));
    }

    #[test]
    fn select_suggestion_adds_tag_and_closes() {
        let mut state = TagFieldState::new()
            .with_tag("a")
            .with_suggestion("a")
            .with_suggestion("b");
        type_text(&mut state, "b");
        TagField.reduce(&mut state, TagFieldAction::SelectSuggestion(1));
        assert_eq!(labels(&state), ["a", "b"]);
        assert_eq!(state.input.text, "");
        assert!(!state.open);
        TagField.reduce(&mut state, TagFieldAction::SelectSuggestion(0));
        assert_eq!(labels(&state), ["a", "b"]);
    }

    #[test]
    fn enter_selects_focused_suggestion() {
        let mut state = TagFieldState::new().with_suggestion("rust");
        TagField.reduce(&mut state, TagFieldAction::NavigateNext);
        TagField.reduce(&mut state, TagFieldAction::NavigateNext);
        TagField.reduce(&mut state, TagFieldAction::Key(Key::Enter));
        assert_eq!(labels(&state), ["rust"]);
        assert!(!state.open);
    }
}
