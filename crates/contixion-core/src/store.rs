use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};

use crate::{Effect, EffectNamespace, Reducer};

/// Runs effects and passes resulting actions to `send`.
/// Implementations that spawn tasks should override `run_namespaced` and `shutdown_namespace`.
pub trait EffectRunner<A> {
    fn run(&self, effect: Effect<A>, send: Arc<dyn Fn(A) + Send + Sync>);

    /// Un-namespaced `EffectId`s must be treated as belonging to `namespace`.
    fn run_namespaced(
        &self,
        _namespace: EffectNamespace,
        effect: Effect<A>,
        send: Arc<dyn Fn(A) + Send + Sync>,
    ) {
        self.run(effect, send);
    }

    /// Stops the namespace's tasks and rejects later runs. Must be idempotent.
    fn shutdown_namespace(&self, _namespace: EffectNamespace) {}
}

/// Owns the state and reducer. Call `send` and `drain` from the same thread.
pub struct Store<R: Reducer> {
    reducer: R,
    state: R::State,
    runner: Arc<dyn EffectRunner<R::Action>>,
    namespace: EffectNamespace,
    send: Arc<dyn Fn(R::Action) + Send + Sync>,
    alive: Arc<AtomicBool>,
    inbox: Receiver<R::Action>,
    shut_down: bool,
}

impl<R: Reducer> Store<R> {
    pub fn new(reducer: R, state: R::State, runner: Arc<dyn EffectRunner<R::Action>>) -> Self {
        Self::with_waker(reducer, state, runner, Arc::new(|| {}))
    }

    /// `wake` is called from any thread after an effect sends an action; call `drain` on the UI
    /// thread.
    pub fn with_waker(
        reducer: R,
        state: R::State,
        runner: Arc<dyn EffectRunner<R::Action>>,
        wake: Arc<dyn Fn() + Send + Sync>,
    ) -> Self {
        let (tx, inbox): (Sender<R::Action>, _) = channel();
        let alive = Arc::new(AtomicBool::new(true));
        let send_alive = alive.clone();
        Self {
            reducer,
            state,
            runner,
            namespace: EffectNamespace::new(),
            send: Arc::new(move |action| {
                if !send_alive.load(Ordering::SeqCst) {
                    return;
                }
                if tx.send(action).is_ok() && send_alive.load(Ordering::SeqCst) {
                    wake();
                }
            }),
            alive,
            inbox,
            shut_down: false,
        }
    }

    pub const fn state(&self) -> &R::State {
        &self.state
    }

    pub const fn namespace(&self) -> EffectNamespace {
        self.namespace
    }

    #[must_use]
    pub const fn is_shut_down(&self) -> bool {
        self.shut_down
    }

    pub fn send(&mut self, action: R::Action) {
        if self.shut_down {
            return;
        }
        let effect = self.reducer.reduce(&mut self.state, action);
        if !matches!(effect, Effect::None) {
            self.runner.run_namespaced(
                self.namespace,
                effect.namespaced(self.namespace),
                self.send.clone(),
            );
        }
    }

    pub fn drain(&mut self) -> usize {
        if self.shut_down {
            return 0;
        }
        let mut count = 0;
        while let Ok(action) = self.inbox.try_recv() {
            self.send(action);
            count += 1;
        }
        count
    }

    /// Stops this store's tasks and suppresses later sends and wakes. Idempotent; `state` stays
    /// readable.
    pub fn shutdown(&mut self) {
        if self.shut_down {
            return;
        }
        self.shut_down = true;
        // Close sending first so that sends during task shutdown do not wake.
        self.alive.store(false, Ordering::SeqCst);
        self.runner.shutdown_namespace(self.namespace);
        while self.inbox.try_recv().is_ok() {}
    }
}

impl<R: Reducer> Drop for Store<R> {
    fn drop(&mut self) {
        self.shutdown();
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use crate::EffectId;

    use futures::StreamExt;
    use futures::executor::block_on;

    use super::*;

    struct Inline;

    impl<A: Send + 'static> EffectRunner<A> for Inline {
        fn run(&self, effect: Effect<A>, send: Arc<dyn Fn(A) + Send + Sync>) {
            let Effect::Stream(stream) = effect else {
                return;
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

    type SendFn = Arc<dyn Fn(u32) + Send + Sync>;

    #[derive(Default)]
    struct Recording {
        runs: Mutex<Vec<EffectNamespace>>,
        shutdowns: Mutex<Vec<EffectNamespace>>,
        sends: Mutex<Vec<SendFn>>,
    }

    impl EffectRunner<u32> for Recording {
        fn run(&self, _effect: Effect<u32>, _send: Arc<dyn Fn(u32) + Send + Sync>) {}

        fn run_namespaced(
            &self,
            namespace: EffectNamespace,
            effect: Effect<u32>,
            send: Arc<dyn Fn(u32) + Send + Sync>,
        ) {
            self.runs.lock().unwrap().push(namespace);
            if let Effect::Cancellable { id, .. } = effect {
                assert_eq!(id.namespace(), namespace);
            }
            self.sends.lock().unwrap().push(send);
        }

        fn shutdown_namespace(&self, namespace: EffectNamespace) {
            self.shutdowns.lock().unwrap().push(namespace);
        }
    }

    struct Slot;

    struct CancellableEcho;

    impl Reducer for CancellableEcho {
        type State = State;
        type Action = u32;

        fn reduce(&mut self, state: &mut State, action: u32) -> Effect<u32> {
            state.log.push(action);
            Effect::run(async move { action + 1 }).cancellable(EffectId::of::<Slot>())
        }
    }

    #[test]
    fn stores_get_distinct_namespaces_and_pass_them_to_the_runner() {
        let runner = Arc::new(Recording::default());
        let mut first = Store::new(CancellableEcho, State::default(), runner.clone());
        let mut second = Store::new(CancellableEcho, State::default(), runner.clone());
        assert_ne!(first.namespace(), second.namespace());
        first.send(0);
        second.send(0);
        assert_eq!(
            *runner.runs.lock().unwrap(),
            [first.namespace(), second.namespace()]
        );
    }

    #[test]
    fn shutdown_is_idempotent_and_drop_does_not_repeat_it() {
        let runner = Arc::new(Recording::default());
        let namespace;
        {
            let mut store = Store::new(Echo, State::default(), runner.clone());
            namespace = store.namespace();
            store.shutdown();
            store.shutdown();
            assert!(store.is_shut_down());
            store.send(0);
            assert_eq!(store.drain(), 0);
            assert_eq!(store.state().log, Vec::<u32>::new());
        }
        assert_eq!(*runner.shutdowns.lock().unwrap(), [namespace]);
    }

    #[test]
    fn drop_shuts_down_the_namespace() {
        let runner = Arc::new(Recording::default());
        let namespace;
        {
            let store = Store::new(Echo, State::default(), runner.clone());
            namespace = store.namespace();
        }
        assert_eq!(*runner.shutdowns.lock().unwrap(), [namespace]);
    }

    #[test]
    fn sends_after_shutdown_do_not_wake() {
        let runner = Arc::new(Recording::default());
        let wakes = Arc::new(AtomicUsize::new(0));
        let counter = wakes.clone();
        let mut store = Store::with_waker(
            CancellableEcho,
            State::default(),
            runner.clone(),
            Arc::new(move || {
                counter.fetch_add(1, Ordering::SeqCst);
            }),
        );
        store.send(0);
        let send = runner.sends.lock().unwrap()[0].clone();
        send(1);
        assert_eq!(wakes.load(Ordering::SeqCst), 1);
        store.shutdown();
        send(2);
        assert_eq!(wakes.load(Ordering::SeqCst), 1);
        assert_eq!(store.drain(), 0);
    }
}
