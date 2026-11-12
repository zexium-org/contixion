//! Scope 合成 + Effect (debounce) + Store の結合。

use std::sync::Arc;
use std::time::Duration;

use contixion_core::{Effect, EffectId, Lens, Prism, Reducer, Scope, Store};
use contixion_runtime::{Executor, Manual};

struct SearchDebounce;

#[derive(Clone, PartialEq, Debug, Default)]
struct Search {
    query: String,
    hits: Option<usize>,
}

#[derive(Clone, Debug, PartialEq)]
enum SearchAction {
    Typed(String),
    Found(usize),
}

struct SearchReducer;

impl Reducer for SearchReducer {
    type State = Search;
    type Action = SearchAction;

    fn reduce(&mut self, state: &mut Search, action: SearchAction) -> Effect<SearchAction> {
        match action {
            SearchAction::Typed(text) => {
                let hits = text.len();
                state.query = text;
                Effect::run(async move { SearchAction::Found(hits) })
                    .debounce(EffectId::of::<SearchDebounce>(), Duration::from_millis(100))
            }
            SearchAction::Found(hits) => {
                state.hits = Some(hits);
                Effect::none()
            }
        }
    }
}

#[derive(Clone, PartialEq, Debug, Default)]
struct App {
    search: Search,
    found_count: u32,
}

#[derive(Clone, Debug, PartialEq)]
enum AppAction {
    Search(SearchAction),
}

struct FoundCounter;

impl Reducer for FoundCounter {
    type State = App;
    type Action = AppAction;

    fn reduce(&mut self, state: &mut App, action: AppAction) -> Effect<AppAction> {
        if let AppAction::Search(SearchAction::Found(_)) = action {
            state.found_count += 1;
        }
        Effect::none()
    }
}

fn app() -> impl Reducer<State = App, Action = AppAction> {
    Scope::new(
        SearchReducer,
        Lens::new(|app: &mut App| &mut app.search),
        Prism::new(|AppAction::Search(a)| Ok(a), AppAction::Search),
    )
    .combine(FoundCounter)
}

#[test]
fn typing_burst_produces_one_search_result_through_scope_and_store() {
    let manual = Manual::new();
    let executor = Arc::new(Executor::new(manual.clone()));
    let mut store = Store::new(app(), App::default(), executor.clone());

    store.send(AppAction::Search(SearchAction::Typed("a".into())));
    manual.advance(Duration::from_millis(50));
    store.send(AppAction::Search(SearchAction::Typed("ab".into())));
    manual.advance(Duration::from_millis(99));
    assert_eq!(store.drain(), 0);
    assert_eq!(store.state().search.hits, None);

    manual.advance(Duration::from_millis(1));
    assert_eq!(store.drain(), 1);
    assert_eq!(store.state().search.query, "ab");
    assert_eq!(store.state().search.hits, Some(2));
    assert_eq!(store.state().found_count, 1);
    assert_eq!(executor.in_flight(), 0);
}
