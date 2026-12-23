use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};

use contixion_core::{Effect, EffectId, EffectNamespace, EffectRunner};
use futures::future::AbortHandle;
use futures::stream::{self, BoxStream, StreamExt};

use crate::Runtime;

struct TaskEntry {
    token: u64,
    handle: AbortHandle,
    /// このタスクの木に現れる名前空間。名前空間の終了時に、配下の
    /// `Scope` の名前空間で登録された取り消し対象も一緒に片付ける。
    namespaces: Vec<EffectNamespace>,
}

#[derive(Default)]
struct Registry {
    next: u64,
    /// `cancel` / `debounce` の対象。`EffectId` に名前空間が含まれるため、
    /// 別の `Scope` / `Store` の実体とは衝突しない。
    entries: HashMap<EffectId, Vec<(u64, AbortHandle)>>,
    /// 起動した全タスク。取り消し可能でない Effect も終了処理で止めるため保持する。
    tasks: HashMap<EffectNamespace, Vec<TaskEntry>>,
    /// 終了済みの名前空間。以後の実行は捨てる。
    dead: HashSet<EffectNamespace>,
    shutdown: bool,
}

impl Registry {
    fn is_closed(&self, namespace: EffectNamespace) -> bool {
        self.shutdown || self.dead.contains(&namespace)
    }

    /// 全ての取り消し対象とタスクを取り除き、止めるべきハンドルを返す。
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

/// `Registry` の登録を、ストリームの破棄時に解除する。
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

/// タスクの登録を、タスクの終了・破棄時に解除する。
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

/// ロックの外で止める。起床したタスクが登録解除でロックを取り直すため。
fn abort_all(handles: Vec<AbortHandle>) {
    for handle in handles {
        handle.abort();
    }
}

/// Effect の木に現れる名前空間を集める。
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
                // 終了後に遅延構築された (Concat の続き等) ものは実行しない。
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
                // 遅延構築の時点では Executor が消えていることがある。その場合は空。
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
        // 名前空間の付いていない id はこの名前空間のものとして扱う。
        // Scope / Store で付いたものはそのまま残る。
        let effect = effect.namespaced(namespace);
        let mut namespaces = vec![namespace];
        collect_namespaces(&effect, &mut namespaces);
        let (stream, handle) = stream::abortable(self.build(effect));
        let token = {
            let mut registry = lock(&self.registry);
            if registry.is_closed(namespace) {
                // 構築中に終了した。登録せず、ストリームごと捨てる。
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
    /// 最後の `Executor` が消えたら全タスクを止める。タスク側は `Weak` しか
    /// 持たないため、実行中タスクがあってもここに到達する。
    fn drop(&mut self) {
        let handles = {
            let mut registry = lock(&self.registry);
            registry.shutdown = true;
            registry.drain_all()
        };
        abort_all(handles);
    }
}

/// `Effect` の木をストリームへ変換し、`Runtime` 上で実行する。`id` ごとの取り消しを管理する。
///
/// `EffectId` には名前空間が含まれるため、別の `Scope` / `Store` の実体が
/// 同じ `id` を使っても干渉しない。`Store` を通さず直接 `run` した Effect は
/// 全て root 名前空間に属し、同じ `id` 同士で干渉する。
///
/// clone は同じ実体を共有する。最後の clone が drop されると全タスクが止まる。
/// 明示的に止める場合は `cancel_all` / `shutdown`、名前空間単位では
/// `EffectRunner::shutdown_namespace` (通常は `Store` の終了が呼ぶ) を使う。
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

    /// 取り消し可能として登録中の Effect 数。
    pub fn in_flight(&self) -> usize {
        lock(&self.inner.registry)
            .entries
            .values()
            .map(Vec::len)
            .sum()
    }

    /// 起動中のタスク数。取り消し可能でない Effect のタスクも含む。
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

    /// 実行中の全タスクと取り消し対象を止める。以後の `run` は受け付ける。
    pub fn cancel_all(&self) {
        let handles = lock(&self.inner.registry).drain_all();
        abort_all(handles);
    }

    /// `namespace` に属する Effect として実行する。名前空間の付いていない
    /// `EffectId` は `namespace` のものとして扱う。
    pub fn run_namespaced<A: Send + 'static>(
        &self,
        namespace: EffectNamespace,
        effect: Effect<A>,
        send: Arc<dyn Fn(A) + Send + Sync>,
    ) {
        self.inner.run(namespace, effect, send);
    }

    /// `namespace` のタスクと取り消し対象を全て止め、以後のその名前空間への
    /// 実行を捨てる。冪等。他の名前空間には影響しない。
    pub fn shutdown_namespace(&self, namespace: EffectNamespace) {
        let handles = {
            let mut registry = lock(&self.inner.registry);
            registry.dead.insert(namespace);
            let tasks = registry.tasks.remove(&namespace).unwrap_or_default();
            // 配下の Scope の名前空間で登録された取り消し対象も片付け、
            // in_flight がタスクの再ポーリングを待たずに 0 へ戻るようにする。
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

    /// 全タスクを止め、以後の `run` を全て捨てる。冪等。clone 先にも効く。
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
