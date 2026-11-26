//! `CollectionCard` ウィジェット (SDD `collection-card` 準拠)。単一の素材でなく、項目の集まりを示すカード。
//!
//! SDD の宣言は説明のみで、option と部品を持たない (archive-only, card の変種)。
//! 項目名を見出しの下へ縦に並べる。枠・塗り・操作状態は `Card` の規則に従い、操作は `Card` の Reducer へ渡す。

use accesskit::Role;
use contixion_core::{Effect, Reducer};

use crate::card::{Card, CardAction, CardState};
use crate::common::Size;
use crate::tokens::{Scale, Theme};
use crate::view::{self, View};

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CollectionCardState {
    pub card: CardState,
    pub items: Vec<String>,
}

impl CollectionCardState {
    #[must_use]
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            card: CardState::new(title),
            items: Vec::new(),
        }
    }

    #[must_use]
    pub fn with_item(mut self, item: impl Into<String>) -> Self {
        self.items.push(item.into());
        self
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        self.card.role()
    }

    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let font = view::font(Size::S, scale);
        let color = view::subdued_color(theme, scale);
        let list = View::column().gap(2.0).with_all(
            self.items
                .iter()
                .map(|item| View::text(item.as_str(), font, 400.0, color)),
        );
        self.card.view_with(theme, scale, vec![list])
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CollectionCardAction {
    Card(CardAction),
    Add(String),
    /// 範囲外は無視する。
    Remove(usize),
}

#[derive(Debug, Default, Clone, Copy)]
pub struct CollectionCard;

impl Reducer for CollectionCard {
    type State = CollectionCardState;
    type Action = CollectionCardAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            CollectionCardAction::Card(action) => {
                return Card
                    .reduce(&mut state.card, action)
                    .map(CollectionCardAction::Card);
            }
            CollectionCardAction::Add(item) => state.items.push(item),
            CollectionCardAction::Remove(index) if index < state.items.len() => {
                state.items.remove(index);
            }
            CollectionCardAction::Remove(_) => {}
        }
        Effect::none()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_and_remove_items() {
        let mut state = CollectionCardState::new("Set").with_item("a");
        CollectionCard.reduce(&mut state, CollectionCardAction::Add("b".into()));
        CollectionCard.reduce(&mut state, CollectionCardAction::Remove(0));
        CollectionCard.reduce(&mut state, CollectionCardAction::Remove(5));
        assert_eq!(state.items, ["b"]);
    }

    #[test]
    fn each_item_adds_one_node() {
        let one = CollectionCardState::new("Set").with_item("a");
        let two = one.clone().with_item("b");
        let count =
            |state: &CollectionCardState| state.view(Theme::Light, Scale::Desktop).node_count();
        assert_eq!(count(&two), count(&one) + 1);
    }

    #[test]
    fn card_actions_reach_the_card() {
        let mut state = CollectionCardState::new("Set");
        CollectionCard.reduce(
            &mut state,
            CollectionCardAction::Card(CardAction::SetLoading(true)),
        );
        assert!(state.card.loading);
    }
}
