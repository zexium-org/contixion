//! `TagGroup` ウィジェット (SDD `tag-group` 準拠)。ラベル・タグの並び・群の操作・補助文を縦に束ねる。
//!
//! 大きさは `options.size` と `tags` が共有するため `with_size` でだけ変える。`label_position` が `Side` のとき
//! ラベルを左に置く。`action_label` があるとき、タグの並びの後ろに操作ボタンを描く。
//! 無効は `Tags` の `SetDisabled` が持つ。タグの操作は `Tags` の Reducer へ渡す。

use std::ops::Deref;

use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_design_data::components::TagGroupPart;
pub use contixion_design_data::components::{TagGroupLabelPosition, TagGroupOptions};

use crate::action_button::ActionButtonState;
use crate::common::{Size, token_length};
use crate::labelled::{Caption, labelled};
use crate::tags::{Tags, TagsAction, TagsState};
use crate::tokens::{Scale, Theme};
use crate::view::View;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TagGroupState {
    options: TagGroupOptions,
    pub tags: TagsState,
    pub label: Option<String>,
    pub description: Option<String>,
}

impl Deref for TagGroupState {
    type Target = TagGroupOptions;

    fn deref(&self) -> &Self::Target {
        &self.options
    }
}

impl TagGroupState {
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
    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    #[must_use]
    pub fn with_tag(mut self, label: impl Into<String>) -> Self {
        self.tags = self.tags.with_item(label, true);
        self
    }

    #[must_use]
    pub fn with_action(mut self, label: impl Into<String>) -> Self {
        self.options.action_label = Some(label.into());
        self
    }

    #[must_use]
    pub fn with_size(mut self, size: Size) -> Self {
        self.options.size = size.into();
        self.tags = self.tags.with_size(size);
        self
    }

    #[must_use]
    pub const fn with_label_position(mut self, position: TagGroupLabelPosition) -> Self {
        self.options.label_position = position;
        self
    }

    #[must_use]
    pub const fn with_hidden_label(mut self, hidden: bool) -> Self {
        self.options.hide_label = hidden;
        self
    }

    fn step(&self) -> Size {
        Size::from(self.options.size)
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::List
    }

    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let size = self.step();
        // `actions` はタグの並びの後ろの群で、`action_label` があるときだけ描く。
        let actions = self.options.action_label.as_ref().map(|label| {
            let mut button = ActionButtonState::new().with_label(label.as_str());
            button.size = size.into();
            View::row()
                .align_center()
                .target(TagGroupPart::Actions as u32)
                .with(
                    button
                        .view(theme, scale)
                        .target(TagGroupPart::ActionButton as u32),
                )
        });
        let body = View::row()
            .gap(token_length("spacing-100", scale, 8.0))
            .align_center()
            .with(
                self.tags
                    .view(theme, scale)
                    .target(TagGroupPart::Tags as u32),
            )
            .with_all(actions);
        labelled(
            &Caption {
                label: self.label.as_deref(),
                hide_label: self.options.hide_label,
                side: matches!(self.options.label_position, TagGroupLabelPosition::Side),
                required: false,
                disabled: self.tags.is_disabled(),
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
        Tags.reduce(&mut state.tags, action)
            .map(TagGroupAction::Tags)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn nodes(state: &TagGroupState) -> usize {
        state.view(Theme::Light, Scale::Desktop).node_count()
    }

    #[test]
    fn hidden_label_draws_less() {
        let shown = TagGroupState::new().with_label("Tags").with_tag("a");
        let hidden = shown.clone().with_hidden_label(true);
        assert!(nodes(&hidden) < nodes(&shown));
    }

    #[test]
    fn actions_and_action_button_are_targeted() {
        fn targets(view: &View, out: &mut Vec<u32>) {
            if let Some(target) = view.target {
                out.push(target);
            }
            for child in &view.children {
                targets(child, out);
            }
        }
        let mut found = Vec::new();
        targets(
            &TagGroupState::new()
                .with_tag("a")
                .with_action("All")
                .view(Theme::Light, Scale::Desktop),
            &mut found,
        );
        for part in [
            TagGroupPart::Tags,
            TagGroupPart::Actions,
            TagGroupPart::ActionButton,
        ] {
            assert!(found.contains(&(part as u32)), "{part:?}");
        }
        // `action_label` がなければ `actions` ごと描かない。
        let mut bare = Vec::new();
        targets(
            &TagGroupState::new()
                .with_tag("a")
                .view(Theme::Light, Scale::Desktop),
            &mut bare,
        );
        assert!(!bare.contains(&(TagGroupPart::Actions as u32)));
        assert!(!bare.contains(&(TagGroupPart::ActionButton as u32)));
    }

    #[test]
    fn action_label_adds_a_button() {
        let plain = TagGroupState::new().with_tag("a");
        assert!(nodes(&plain.clone().with_action("All")) > nodes(&plain));
    }

    #[test]
    fn size_is_shared_with_tags() {
        let state = TagGroupState::new().with_size(Size::L);
        assert_eq!(Size::from(state.tags.size), Size::L);
        assert_eq!(state.step(), Size::L);
    }

    #[test]
    fn tag_actions_reach_the_tags() {
        let mut state = TagGroupState::new().with_tag("a").with_tag("b");
        TagGroup.reduce(&mut state, TagGroupAction::Tags(TagsAction::Remove(0)));
        assert_eq!(state.tags.items.len(), 1);
    }
}
