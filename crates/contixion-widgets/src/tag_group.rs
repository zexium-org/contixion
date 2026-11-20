//! `TagGroup` ウィジェット (S2)。ラベルと補助文を持つ `Tags`。操作は `Tags` の Reducer へ渡す。

use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_tokens::{Scale, Theme};

use crate::field_label::FieldLabelState;
use crate::help_text::HelpTextState;
use crate::tags::{Tags, TagsAction, TagsState};
use crate::view::View;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TagGroupState {
    pub label: String,
    pub tags: TagsState,
    pub help_text: Option<String>,
}

impl TagGroupState {
    #[must_use]
    pub fn new(label: impl Into<String>, tags: TagsState) -> Self {
        Self {
            label: label.into(),
            tags,
            help_text: None,
        }
    }

    #[must_use]
    pub fn with_help_text(mut self, text: impl Into<String>) -> Self {
        self.help_text = Some(text.into());
        self
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::Group
    }

    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        View::column()
            .gap(4.0)
            .with(FieldLabelState::new(self.label.as_str()).view(theme, scale))
            .with(self.tags.view(theme, scale))
            .with_all(
                self.help_text
                    .as_deref()
                    .map(|text| HelpTextState::new(text).view(theme, scale)),
            )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TagGroupAction {
    Tags(TagsAction),
}

#[derive(Debug, Default, Clone, Copy)]
pub struct TagGroup;

impl Reducer for TagGroup {
    type State = TagGroupState;
    type Action = TagGroupAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        let TagGroupAction::Tags(action) = action;
        Tags.reduce(&mut state.tags, action).map(TagGroupAction::Tags)
    }
}
