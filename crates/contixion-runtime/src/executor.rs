use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use contixion_core::{Effect, EffectId, EffectRunner};
use futures::future::AbortHandle;
use futures::stream::{self, BoxStream, StreamExt};

use crate::Runtime;

#[derive(Default)]
struct Registry {
    next: u64,
    entries: HashMap<EffectId, Vec<(u64, AbortHandle)>>,
}

/// `Registry` の登録を、ストリームの破棄時に解除する。
struct Registration {
    registry: Arc<Mutex<Registry>>,
    id: EffectId,
    token: u64,
}

impl Drop for Registration {
    fn drop(&mut self) {
        let mut registry = lock(&self.registry);
        if let Some(entries) = registry.entries.get_mut(&self.id) {
            entries.retain(|(token, _)| *token != self.token);
            if entries.is_empty() {
                registry.entries.remove(&self.id);
            }
        }
    }
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// `Effect` の木をストリームへ変換し、`Runtime` 上で実行する。`id` ごとの取り消しを管理する。
pub struct Executor<R> {
    runtime: Arc<R>,
    registry: Arc<Mutex<Registry>>,
}

impl<R> Clone for Executor<R> {
    fn clone(&self) -> Self {
        Self {
            runtime: self.runtime.clone(),
            registry: self.registry.clone(),
        }
    }
}

impl<R: Runtime> Executor<R> {
    pub fn new(runtime: R) -> Self {
        Self {
            runtime: Arc::new(runtime),
            registry: Arc::default(),
        }
    }

    /// 取り消し可能として登録中の Effect 数。
    pub fn in_flight(&self) -> usize {
        lock(&self.registry).entries.values().map(Vec::len).sum()
    }

    fn cancel(&self, id: EffectId) {
        let handles = lock(&self.registry).entries.remove(&id);
        for (_, handle) in handles.into_iter().flatten() {
            handle.abort();
        }
    }

    fn register<A: Send + 'static>(
        &self,
        id: EffectId,
        stream: BoxStream<'static, A>,
    ) -> BoxStream<'static, A> {
        let (stream, handle) = stream::abortable(stream);
        let token = {
            let mut registry = lock(&self.registry);
            let token = registry.next;
            registry.next += 1;
            registry
                .entries
                .entry(id)
                .or_default()
                .push((token, handle));
            token
        };
        let registration = Registration {
            registry: self.registry.clone(),
            id,
            token,
        };
        stream
            .map(move |a| {
                let _held = &registration;
                a
            })
            .boxed()
    }

    fn build<A: Send + 'static>(&self, effect: Effect<A>) -> BoxStream<'static, A> {
        match effect {
            Effect::None => stream::empty().boxed(),
            Effect::Stream(s) => s,
            Effect::Merge(effects) => {
                stream::select_all(effects.into_iter().map(|e| self.build(e))).boxed()
            }
            Effect::Concat(effects) => {
                let executor = self.clone();
                stream::iter(effects)
                    .flat_map(move |e| executor.build(e))
                    .boxed()
            }
            Effect::Cancellable { id, effect } => self.register(id, self.build(*effect)),
            Effect::Debounce { id, delay, effect } => {
                self.cancel(id);
                let executor = self.clone();
                let sleep = self.runtime.sleep(delay);
                let inner = stream::once(async move {
                    sleep.await;
                    executor.build(*effect)
                })
                .flatten()
                .boxed();
                self.register(id, inner)
            }
            Effect::Cancel(id) => {
                self.cancel(id);
                stream::empty().boxed()
            }
        }
    }
}

impl<R: Runtime, A: Send + 'static> EffectRunner<A> for Executor<R> {
    fn run(&self, effect: Effect<A>, send: Arc<dyn Fn(A) + Send + Sync>) {
        if matches!(effect, Effect::None) {
            return;
        }
        let mut stream = self.build(effect);
        self.runtime.spawn(Box::pin(async move {
            while let Some(action) = stream.next().await {
                send(action);
            }
        }));
    }
}
