use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};

use contixion_core::{Effect, EffectId, EffectNamespace, EffectRunner};
use futures::future::AbortHandle;
use futures::stream::{self, BoxStream, StreamExt};

use crate::Runtime;

struct TaskEntry {
    token: u64,
    handle: AbortHandle,
    namespaces: Vec<EffectNamespace>,
}

#[derive(Default)]
struct Registry {
    next: u64,
    /// `EffectId`s include the namespace, so instances do not collide.
    entries: HashMap<EffectId, Vec<(u64, AbortHandle)>>,
    /// Includes non-cancellable tasks so shutdown can stop them.
    tasks: HashMap<EffectNamespace, Vec<TaskEntry>>,
    dead: HashSet<EffectNamespace>,
    shutdown: bool,
}

impl Registry {
    fn is_closed(&self, namespace: EffectNamespace) -> bool {
        self.shutdown || self.dead.contains(&namespace)
    }

    fn drain_all(&mut self) -> Vec<AbortHandle> {
        let mut handles: Vec<AbortHandle> = self
            .entries
            .drain()
            .flat_map(|(_, entries)| entries.into_iter().map(|(_, handle)| handle))
            .collect();
        handles.extend(
            self.tasks
                .drain()
                .flat_map(|(_, tasks)| tasks.into_iter().map(|task| task.handle)),
        );
        handles
    }
}

struct Registration {
    registry: Weak<Mutex<Registry>>,
    id: EffectId,
    token: u64,
}

impl Drop for Registration {
    fn drop(&mut self) {
        let Some(registry) = self.registry.upgrade() else {
            return;
        };
        let mut registry = lock(&registry);
        if let Some(entries) = registry.entries.get_mut(&self.id) {
            entries.retain(|(token, _)| *token != self.token);
            if entries.is_empty() {
                registry.entries.remove(&self.id);
            }
        }
    }
}

struct TaskRegistration {
    registry: Weak<Mutex<Registry>>,
    namespace: EffectNamespace,
    token: u64,
}

impl Drop for TaskRegistration {
    fn drop(&mut self) {
        let Some(registry) = self.registry.upgrade() else {
            return;
        };
        let mut registry = lock(&registry);
        if let Some(tasks) = registry.tasks.get_mut(&self.namespace) {
            tasks.retain(|task| task.token != self.token);
            if tasks.is_empty() {
                registry.tasks.remove(&self.namespace);
            }
        }
    }
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Abort outside the lock: woken tasks re-lock to deregister.
fn abort_all(handles: Vec<AbortHandle>) {
    for handle in handles {
        handle.abort();
    }
}

fn collect_namespaces<A>(effect: &Effect<A>, out: &mut Vec<EffectNamespace>) {
    match effect {
        Effect::None | Effect::Stream(_) => {}
        Effect::Merge(effects) | Effect::Concat(effects) => {
            for effect in effects {
                collect_namespaces(effect, out);
            }
        }
        Effect::Cancellable { id, effect } | Effect::Debounce { id, effect, .. } => {
            if !out.contains(&id.namespace()) {
                out.push(id.namespace());
            }
            collect_namespaces(effect, out);
        }
        Effect::Cancel(id) => {
            if !out.contains(&id.namespace()) {
                out.push(id.namespace());
            }
        }
    }
}

struct Inner<R> {
    runtime: Arc<R>,
    registry: Arc<Mutex<Registry>>,
}

impl<R: Runtime> Inner<R> {
    fn cancel(&self, id: EffectId) {
        let handles = lock(&self.registry).entries.remove(&id);
        abort_all(
            handles
                .into_iter()
                .flatten()
                .map(|(_, handle)| handle)
                .collect(),
        );
    }

    fn register<A: Send + 'static>(
        &self,
        id: EffectId,
        stream: BoxStream<'static, A>,
    ) -> BoxStream<'static, A> {
        let (stream, handle) = stream::abortable(stream);
        let token = {
            let mut registry = lock(&self.registry);
            if registry.is_closed(id.namespace()) {
                // Do not run effects built lazily (e.g. later in a concat) after shutdown.
                drop(registry);
                drop(stream);
                return stream::empty().boxed();
            }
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
            registry: Arc::downgrade(&self.registry),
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

    fn build<A: Send + 'static>(self: &Arc<Self>, effect: Effect<A>) -> BoxStream<'static, A> {
        match effect {
            Effect::None => stream::empty().boxed(),
            Effect::Stream(s) => s,
            Effect::Merge(effects) => {
                stream::select_all(effects.into_iter().map(|e| self.build(e))).boxed()
            }
            Effect::Concat(effects) => {
                let inner = Arc::downgrade(self);
                stream::iter(effects)
                    .flat_map(move |e| match inner.upgrade() {
                        Some(inner) => inner.build(e),
                        None => stream::empty().boxed(),
                    })
                    .boxed()
            }
            Effect::Cancellable { id, effect } => self.register(id, self.build(*effect)),
            Effect::Debounce { id, delay, effect } => {
                self.cancel(id);
                let inner = Arc::downgrade(self);
                let sleep = self.runtime.sleep(delay);
                let delayed = stream::once(async move {
                    sleep.await;
                    match inner.upgrade() {
                        Some(inner) => inner.build(*effect),
                        None => stream::empty().boxed(),
                    }
                })
                .flatten()
                .boxed();
                self.register(id, delayed)
            }
            Effect::Cancel(id) => {
                self.cancel(id);
                stream::empty().boxed()
            }
        }
    }

    fn run<A: Send + 'static>(
        self: &Arc<Self>,
        namespace: EffectNamespace,
        effect: Effect<A>,
        send: Arc<dyn Fn(A) + Send + Sync>,
    ) {
        if matches!(effect, Effect::None) {
            return;
        }
        if lock(&self.registry).is_closed(namespace) {
            return;
        }
        let effect = effect.namespaced(namespace);
        let mut namespaces = vec![namespace];
        collect_namespaces(&effect, &mut namespaces);
        let (stream, handle) = stream::abortable(self.build(effect));
        let token = {
            let mut registry = lock(&self.registry);
            if registry.is_closed(namespace) {
                // Shut down while building; drop without registering.
                drop(registry);
                drop(stream);
                return;
            }
            let token = registry.next;
            registry.next += 1;
            registry
                .tasks
                .entry(namespace)
                .or_default()
                .push(TaskEntry {
                    token,
                    handle,
                    namespaces,
                });
            token
        };
        let registration = TaskRegistration {
            registry: Arc::downgrade(&self.registry),
            namespace,
            token,
        };
        let mut stream = stream;
        self.runtime.spawn(Box::pin(async move {
            let _registration = registration;
            while let Some(action) = stream.next().await {
                send(action);
            }
        }));
    }
}

impl<R> Drop for Inner<R> {
    /// Tasks hold only `Weak`, so this is reached even while they run.
    fn drop(&mut self) {
        let handles = {
            let mut registry = lock(&self.registry);
            registry.shutdown = true;
            registry.drain_all()
        };
        abort_all(handles);
    }
}

/// Turns an `Effect` tree into streams on a `Runtime` and manages cancellation.
/// Clones share state; dropping the last one stops all tasks.
/// Effects run without a `Store` use the root namespace.
pub struct Executor<R> {
    inner: Arc<Inner<R>>,
}

impl<R> Clone for Executor<R> {
    fn clone(&self) -> Self {
        Self {
            inner: self.inner.clone(),
        }
    }
}

impl<R: Runtime> Executor<R> {
    pub fn new(runtime: R) -> Self {
        Self {
            inner: Arc::new(Inner {
                runtime: Arc::new(runtime),
                registry: Arc::default(),
            }),
        }
    }

    pub fn in_flight(&self) -> usize {
        lock(&self.inner.registry)
            .entries
            .values()
            .map(Vec::len)
            .sum()
    }

    pub fn task_count(&self) -> usize {
        lock(&self.inner.registry)
            .tasks
            .values()
            .map(Vec::len)
            .sum()
    }

    #[must_use]
    pub fn is_shutdown(&self) -> bool {
        lock(&self.inner.registry).shutdown
    }

    pub fn cancel_all(&self) {
        let handles = lock(&self.inner.registry).drain_all();
        abort_all(handles);
    }

    pub fn run_namespaced<A: Send + 'static>(
        &self,
        namespace: EffectNamespace,
        effect: Effect<A>,
        send: Arc<dyn Fn(A) + Send + Sync>,
    ) {
        self.inner.run(namespace, effect, send);
    }

    pub fn shutdown_namespace(&self, namespace: EffectNamespace) {
        let handles = {
            let mut registry = lock(&self.inner.registry);
            registry.dead.insert(namespace);
            let tasks = registry.tasks.remove(&namespace).unwrap_or_default();
            // Also clear ids registered under nested `Scope`s so `in_flight` reaches 0 without a
            // re-poll.
            let mut namespaces: Vec<EffectNamespace> = vec![namespace];
            for task in &tasks {
                for ns in &task.namespaces {
                    if !namespaces.contains(ns) {
                        namespaces.push(*ns);
                    }
                }
            }
            let mut handles: Vec<AbortHandle> = tasks.into_iter().map(|task| task.handle).collect();
            registry.entries.retain(|id, entries| {
                if namespaces.contains(&id.namespace()) {
                    handles.extend(entries.drain(..).map(|(_, handle)| handle));
                    false
                } else {
                    true
                }
            });
            handles
        };
        abort_all(handles);
    }

    pub fn shutdown(&self) {
        let handles = {
            let mut registry = lock(&self.inner.registry);
            registry.shutdown = true;
            registry.drain_all()
        };
        abort_all(handles);
    }
}

impl<R: Runtime, A: Send + 'static> EffectRunner<A> for Executor<R> {
    fn run(&self, effect: Effect<A>, send: Arc<dyn Fn(A) + Send + Sync>) {
        self.inner.run(EffectNamespace::root(), effect, send);
    }

    fn run_namespaced(
        &self,
        namespace: EffectNamespace,
        effect: Effect<A>,
        send: Arc<dyn Fn(A) + Send + Sync>,
    ) {
        self.inner.run(namespace, effect, send);
    }

    fn shutdown_namespace(&self, namespace: EffectNamespace) {
        Executor::shutdown_namespace(self, namespace);
    }
}
