//! `UserCard` ウィジェット (SDD `user-card` 準拠)。利用者の識別 (アバターと名前) を示すカード。
//!
//! SDD の宣言は `title` の 1 部品のみで、option と状態を持たない (archive-only, card の変種)。
//! 枠・塗り・操作状態は `Card` の規則に従い、操作は `Card` の Reducer へ渡す。

use accesskit::Role;
use contixion_core::{Effect, Reducer};

use crate::avatar::AvatarState;
use crate::card::{Card, CardAction, CardState};
use crate::tokens::{Scale, Theme};
use crate::view::View;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct UserCardState {
    pub card: CardState,
    pub avatar: AvatarState,
}

impl UserCardState {
    /// 名前 `name` をカードの見出しとアバターの代替文にする。
    #[must_use]
    pub fn new(name: impl Into<String>) -> Self {
        let name = name.into();
        let mut avatar = AvatarState::new();
        avatar.alt_text.clone_from(&name);
        Self {
            card: CardState::new(name),
            avatar,
        }
    }

    #[must_use]
    pub fn with_subtitle(mut self, subtitle: impl Into<String>) -> Self {
        self.card.description = Some(subtitle.into());
        self
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        self.card.role()
    }

    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        self.card
            .view_with(theme, scale, vec![self.avatar.view(theme, scale)])
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UserCardAction {
    Card(CardAction),
}

#[derive(Debug, Default, Clone, Copy)]
pub struct UserCard;

impl Reducer for UserCard {
    type State = UserCardState;
    type Action = UserCardAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        let UserCardAction::Card(action) = action;
        Card.reduce(&mut state.card, action)
            .map(UserCardAction::Card)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn name_feeds_title_and_avatar() {
        let state = UserCardState::new("Ada");
        assert_eq!(state.card.title, "Ada");
        assert_eq!(state.avatar.alt_text, "Ada");
    }

    #[test]
    fn card_actions_reach_the_card() {
        let mut state = UserCardState::new("Ada");
        UserCard.reduce(
            &mut state,
            UserCardAction::Card(CardAction::SetSelected(true)),
        );
        assert!(state.card.selected);
    }

    #[test]
    fn avatar_adds_nodes_to_the_card() {
        let state = UserCardState::new("Ada");
        let plain = state.card.view(Theme::Light, Scale::Desktop).node_count();
        assert!(state.view(Theme::Light, Scale::Desktop).node_count() > plain);
    }
}
