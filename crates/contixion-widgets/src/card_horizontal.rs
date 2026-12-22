//! `CardHorizontal` ウィジェット (SDD `card-horizontal` 準拠)。プレビューと内容を左右に並べるカード。
//!
//! SDD の宣言は `default` 状態のみで、option を持たない (archive-only, card の変種)。
//! `Card` の `horizontal` を常に有効にする。枠・塗り・操作状態は `Card` の規則に従い、操作は `Card` の Reducer へ渡す。

use accesskit::Role;
use contixion_core::{Effect, Reducer};

use crate::card::{Card, CardAction, CardState};
use crate::tokens::{Scale, Theme};
use crate::view::View;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardHorizontalState {
    pub card: CardState,
}

impl Default for CardHorizontalState {
    fn default() -> Self {
        Self::new(String::new())
    }
}

impl CardHorizontalState {
    #[must_use]
    pub fn new(title: impl Into<String>) -> Self {
        let mut card = CardState::new(title);
        card.horizontal = true;
        Self { card }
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

    /// `preview` を内容の左に置く。
    #[must_use]
    pub fn view_with(&self, theme: Theme, scale: Scale, preview: View) -> View {
        self.card.view_with(theme, scale, vec![preview])
    }

    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        self.card.view(theme, scale)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CardHorizontalAction {
    Card(CardAction),
}

#[derive(Debug, Default, Clone, Copy)]
pub struct CardHorizontal;

impl Reducer for CardHorizontal {
    type State = CardHorizontalState;
    type Action = CardHorizontalAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        let CardHorizontalAction::Card(action) = action;
        Card.reduce(&mut state.card, action)
            .map(CardHorizontalAction::Card)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn always_horizontal() {
        assert!(CardHorizontalState::new("t").card.horizontal);
        assert!(CardHorizontalState::default().card.horizontal);
    }

    #[test]
    fn preview_adds_its_nodes() {
        let state = CardHorizontalState::new("t");
        let preview = View::boxed().size(40.0, 40.0);
        let plain = state.view(Theme::Light, Scale::Desktop).node_count();
        let with = state
            .view_with(Theme::Light, Scale::Desktop, preview)
            .node_count();
        assert_eq!(with, plain + 2);
    }

    #[test]
    fn card_actions_reach_the_card() {
        let mut state = CardHorizontalState::new("t");
        CardHorizontal.reduce(
            &mut state,
            CardHorizontalAction::Card(CardAction::SetSelected(true)),
        );
        assert!(state.card.selected);
    }
}
