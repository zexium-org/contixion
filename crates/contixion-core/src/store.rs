use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, channel};

use crate::{Effect, Reducer};

/// `Effect` を実行し、生成した Action を `send` へ渡す。`Effect` の組み立ては同期、結果の送信は非同期でよい。
pub trait EffectRunner<A> {
    fn run(&self, effect: Effect<A>, send: Arc<dyn Fn(A) + Send + Sync>);
}

/// `State` と `Reducer` を保持する。`send` と `drain` は同じスレッドから呼ぶ。
pub struct Store<R: Reducer> {
    reducer: R,
    state: R::State,
    runner: Arc<dyn EffectRunner<R::Action>>,
    send: Arc<dyn Fn(R::Action) + Send + Sync>,
    inbox: Receiver<R::Action>,
}

impl<R: Reducer> Store<R> {
    pub fn new(reducer: R, state: R::State, runner: Arc<dyn EffectRunner<R::Action>>) -> Self {
        Self::with_waker(reducer, state, runner, Arc::new(|| {}))
    }

    /// `wake` は Effect が Action を送り返すたびに、送信直後に任意のスレッドから呼ばれる。
    /// UI スレッドの起床に使い、起床後に `drain` を呼ぶ。
    pub fn with_waker(
        reducer: R,
        state: R::State,
        runner: Arc<dyn EffectRunner<R::Action>>,
        wake: Arc<dyn Fn() + Send + Sync>,
    ) -> Self {
        let (tx, inbox): (Sender<R::Action>, _) = channel();
        Self {
            reducer,
            state,
            runner,
            send: Arc::new(move |action| {
                let _ = tx.send(action);
                wake();
            }),
            inbox,
        }
    }

    pub const fn state(&self) -> &R::State {
        &self.state
    }

    /// Reducer を実行し、返った Effect を `runner` へ渡す。
    pub fn send(&mut self, action: R::Action) {
        let effect = self.reducer.reduce(&mut self.state, action);
        if !matches!(effect, Effect::None) {
            self.runner.run(effect, self.send.clone());
        }
    }

    /// Effect が送り返した Action を空になるまで処理し、処理した件数を返す。
    pub fn drain(&mut self) -> usize {
        let mut count = 0;
        while let Ok(action) = self.inbox.try_recv() {
            self.send(action);
            count += 1;
        }
        count
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use futures::StreamExt;
    use futures::executor::block_on;

    use super::*;

    struct Inline;

    impl<A: Send + 'static> EffectRunner<A> for Inline {
        fn run(&self, effect: Effect<A>, send: Arc<dyn Fn(A) + Send + Sync>) {
            let Effect::Stream(stream) = effect else {
                panic!("stream only")
            };
            block_on(stream.for_each(|a| {
                send(a);
                std::future::ready(())
            }));
        }
    }

    #[derive(Clone, PartialEq, Debug, Default)]
    struct State {
        log: Vec<u32>,
    }

    struct Echo;

    impl Reducer for Echo {
        type State = State;
        type Action = u32;

        fn reduce(&mut self, state: &mut State, action: u32) -> Effect<u32> {
            state.log.push(action);
            if action < 3 {
                Effect::run(async move { action + 1 })
            } else {
                Effect::none()
            }
        }
    }

    #[test]
    fn waker_runs_once_per_action_sent_by_an_effect() {
        let wakes = Arc::new(AtomicUsize::new(0));
        let counter = wakes.clone();
        let mut store = Store::with_waker(
            Echo,
            State::default(),
            Arc::new(Inline),
            Arc::new(move || {
                counter.fetch_add(1, Ordering::SeqCst);
            }),
        );
        store.send(0);
        assert_eq!(wakes.load(Ordering::SeqCst), 1);
        store.drain();
        assert_eq!(wakes.load(Ordering::SeqCst), 3);
    }

    #[test]
    fn drain_feeds_effect_actions_back_until_the_inbox_is_empty() {
        let mut store = Store::new(Echo, State::default(), Arc::new(Inline));
        store.send(0);
        assert_eq!(store.state().log, [0]);
        assert_eq!(store.drain(), 3);
        assert_eq!(store.state().log, [0, 1, 2, 3]);
        assert_eq!(store.drain(), 0);
    }
}
