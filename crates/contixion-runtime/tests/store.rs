//! Scope 合成 + Effect (debounce) + Store の結合。

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::Duration;

use contixion_core::{Effect, EffectId, Lens, Prism, Reducer, Scope, Store};
use contixion_runtime::{Executor, Manual, Runtime};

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
    Cancel,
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
            SearchAction::Cancel => Effect::cancel(EffectId::of::<SearchDebounce>()),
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

#[derive(Clone, PartialEq, Debug, Default)]
struct Pair {
    left: Search,
    right: Search,
}

#[derive(Clone, Debug, PartialEq)]
enum PairAction {
    Left(SearchAction),
    Right(SearchAction),
}

/// 同じ子 Reducer を 2 つの Scope で並べる。子の EffectId は両方とも
/// `EffectId::of::<SearchDebounce>()` で同一。
fn pair() -> impl Reducer<State = Pair, Action = PairAction> {
    Scope::new(
        SearchReducer,
        Lens::new(|pair: &mut Pair| &mut pair.left),
        Prism::new(
            |action| match action {
                PairAction::Left(a) => Ok(a),
                other => Err(other),
            },
            PairAction::Left,
        ),
    )
    .combine(Scope::new(
        SearchReducer,
        Lens::new(|pair: &mut Pair| &mut pair.right),
        Prism::new(
            |action| match action {
                PairAction::Right(a) => Ok(a),
                other => Err(other),
            },
            PairAction::Right,
        ),
    ))
}

#[test]
fn two_scoped_instances_debounce_independently() {
    let manual = Manual::new();
    let executor = Arc::new(Executor::new(manual.clone()));
    let mut store = Store::new(pair(), Pair::default(), executor.clone());

    store.send(PairAction::Left(SearchAction::Typed("a".into())));
    store.send(PairAction::Right(SearchAction::Typed("bb".into())));
    manual.advance(Duration::from_millis(100));

    assert_eq!(store.drain(), 2);
    assert_eq!(store.state().left.hits, Some(1));
    assert_eq!(store.state().right.hits, Some(2));
    assert_eq!(executor.in_flight(), 0);
    assert_eq!(executor.task_count(), 0);
}

#[test]
fn two_scoped_instances_cancel_independently() {
    let manual = Manual::new();
    let executor = Arc::new(Executor::new(manual.clone()));
    let mut store = Store::new(pair(), Pair::default(), executor.clone());

    store.send(PairAction::Left(SearchAction::Typed("a".into())));
    store.send(PairAction::Right(SearchAction::Typed("bb".into())));
    manual.advance(Duration::from_millis(50));
    store.send(PairAction::Left(SearchAction::Cancel));
    manual.advance(Duration::from_millis(100));

    assert_eq!(store.drain(), 1);
    assert_eq!(store.state().left.hits, None);
    assert_eq!(store.state().right.hits, Some(2));
    assert_eq!(executor.in_flight(), 0);
}

#[test]
fn two_stores_sharing_an_executor_are_independent_and_drop_is_scoped() {
    let manual = Manual::new();
    let executor = Arc::new(Executor::new(manual.clone()));
    let wakes = [Arc::new(AtomicUsize::new(0)), Arc::new(AtomicUsize::new(0))];
    let waker = |counter: &Arc<AtomicUsize>| {
        let counter = counter.clone();
        Arc::new(move || {
            counter.fetch_add(1, Ordering::SeqCst);
        }) as Arc<dyn Fn() + Send + Sync>
    };
    let mut first = Store::with_waker(app(), App::default(), executor.clone(), waker(&wakes[0]));
    let mut second = Store::with_waker(app(), App::default(), executor.clone(), waker(&wakes[1]));

    // 同じ EffectId の debounce でも互いを取り消さない。
    first.send(AppAction::Search(SearchAction::Typed("a".into())));
    second.send(AppAction::Search(SearchAction::Typed("bb".into())));
    manual.advance(Duration::from_millis(100));
    assert_eq!(first.drain(), 1);
    assert_eq!(second.drain(), 1);
    assert_eq!(first.state().search.hits, Some(1));
    assert_eq!(second.state().search.hits, Some(2));

    // 片方を drop しても、もう片方のタスクと wake は止まらない。
    first.send(AppAction::Search(SearchAction::Typed("ccc".into())));
    second.send(AppAction::Search(SearchAction::Typed("dddd".into())));
    manual.advance(Duration::from_millis(50));
    drop(first);
    manual.advance(Duration::from_millis(100));
    assert_eq!(second.drain(), 1);
    assert_eq!(second.state().search.hits, Some(4));
    assert_eq!(wakes[0].load(Ordering::SeqCst), 1);
    assert_eq!(wakes[1].load(Ordering::SeqCst), 2);
    assert_eq!(executor.in_flight(), 0);
    assert_eq!(executor.task_count(), 0);
}

#[derive(Clone, PartialEq, Debug, Default)]
struct SlowState {
    done: bool,
}

#[derive(Clone, Debug, PartialEq)]
enum SlowAction {
    Start,
    Done,
}

/// 取り消し可能でない素の Effect。終了処理がタスク自体を止めることの検証用。
struct Slow {
    manual: Manual,
    finished: Arc<AtomicBool>,
}

impl Reducer for Slow {
    type State = SlowState;
    type Action = SlowAction;

    fn reduce(&mut self, state: &mut SlowState, action: SlowAction) -> Effect<SlowAction> {
        match action {
            SlowAction::Start => {
                let manual = self.manual.clone();
                let finished = self.finished.clone();
                Effect::run(async move {
                    manual.sleep(Duration::from_millis(100)).await;
                    finished.store(true, Ordering::SeqCst);
                    SlowAction::Done
                })
            }
            SlowAction::Done => {
                state.done = true;
                Effect::none()
            }
        }
    }
}

fn slow_store(
    manual: &Manual,
    executor: &Arc<Executor<Manual>>,
    wakes: &Arc<AtomicUsize>,
) -> (Store<Slow>, Arc<AtomicBool>) {
    let finished = Arc::new(AtomicBool::new(false));
    let counter = wakes.clone();
    let store = Store::with_waker(
        Slow {
            manual: manual.clone(),
            finished: finished.clone(),
        },
        SlowState::default(),
        executor.clone(),
        Arc::new(move || {
            counter.fetch_add(1, Ordering::SeqCst);
        }),
    );
    (store, finished)
}

#[test]
fn dropping_a_store_stops_its_task_and_wake() {
    let manual = Manual::new();
    let executor = Arc::new(Executor::new(manual.clone()));
    let wakes = Arc::new(AtomicUsize::new(0));
    let (mut store, finished) = slow_store(&manual, &executor, &wakes);

    store.send(SlowAction::Start);
    manual.run_until_stalled();
    assert_eq!(executor.task_count(), 1);

    drop(store);
    assert_eq!(executor.task_count(), 0);
    manual.advance(Duration::from_millis(500));
    assert!(!finished.load(Ordering::SeqCst));
    assert_eq!(wakes.load(Ordering::SeqCst), 0);
    assert_eq!(executor.in_flight(), 0);
}

#[test]
fn store_shutdown_stops_its_task_and_wake_and_ignores_later_sends() {
    let manual = Manual::new();
    let executor = Arc::new(Executor::new(manual.clone()));
    let wakes = Arc::new(AtomicUsize::new(0));
    let (mut store, finished) = slow_store(&manual, &executor, &wakes);

    store.send(SlowAction::Start);
    manual.run_until_stalled();
    store.shutdown();
    assert!(store.is_shut_down());
    assert_eq!(executor.task_count(), 0);

    store.send(SlowAction::Start);
    manual.advance(Duration::from_millis(500));
    assert!(!finished.load(Ordering::SeqCst));
    assert_eq!(wakes.load(Ordering::SeqCst), 0);
    assert_eq!(store.drain(), 0);
    assert!(!store.state().done);
    store.shutdown();
}
