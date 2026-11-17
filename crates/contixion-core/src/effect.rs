use std::any::TypeId;
use std::future::Future;
use std::sync::Arc;
use std::time::Duration;

use futures::stream::{self, BoxStream, Stream, StreamExt};

/// 取り消し対象の識別子。型 `K` と実体番号の組。
#[must_use]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct EffectId {
    kind: TypeId,
    instance: u64,
}

impl EffectId {
    pub const fn of<K: 'static>() -> Self {
        Self::with::<K>(0)
    }

    pub const fn with<K: 'static>(instance: u64) -> Self {
        Self {
            kind: TypeId::of::<K>(),
            instance,
        }
    }
}

/// 葉が `Stream<Item = A>` の木。解釈は `EffectRunner` が行う。
pub enum Effect<A> {
    None,
    Stream(BoxStream<'static, A>),
    Merge(Vec<Self>),
    Concat(Vec<Self>),
    Cancellable {
        id: EffectId,
        effect: Box<Self>,
    },
    Debounce {
        id: EffectId,
        delay: Duration,
        effect: Box<Self>,
    },
    Cancel(EffectId),
}

impl<A: Send + 'static> Effect<A> {
    #[must_use]
    pub const fn none() -> Self {
        Self::None
    }

    /// `future` の出力を 1 件の Action として送る。
    pub fn run(future: impl Future<Output = A> + Send + 'static) -> Self {
        Self::stream(stream::once(future))
    }

    pub fn stream(stream: impl Stream<Item = A> + Send + 'static) -> Self {
        Self::Stream(stream.boxed())
    }

    /// 全 Effect を同時に開始する。`None` は除く。
    pub fn merge(effects: impl IntoIterator<Item = Self>) -> Self {
        Self::collect(effects, Self::Merge)
    }

    /// 前の Effect の完了後に次を開始する。`None` は除く。
    pub fn concat(effects: impl IntoIterator<Item = Self>) -> Self {
        Self::collect(effects, Self::Concat)
    }

    /// `cancel(id)` で取り消せるようにする。
    #[must_use]
    pub fn cancellable(self, id: EffectId) -> Self {
        Self::Cancellable {
            id,
            effect: Box::new(self),
        }
    }

    /// 同じ `id` の待機中・実行中の Effect を取り消し、`delay` 後に実行する。`cancel(id)` で取り消せる。
    #[must_use]
    pub fn debounce(self, id: EffectId, delay: Duration) -> Self {
        Self::Debounce {
            id,
            delay,
            effect: Box::new(self),
        }
    }

    /// `id` で登録された全 Effect を取り消す。
    #[must_use]
    pub const fn cancel(id: EffectId) -> Self {
        Self::Cancel(id)
    }

    pub fn map<B: Send + 'static>(self, f: impl Fn(A) -> B + Send + Sync + 'static) -> Effect<B> {
        self.map_shared(Arc::new(f))
    }

    fn map_shared<B: Send + 'static>(self, f: Arc<dyn Fn(A) -> B + Send + Sync>) -> Effect<B> {
        let each = |effects: Vec<Self>, f: &Arc<dyn Fn(A) -> B + Send + Sync>| {
            effects
                .into_iter()
                .map(|e| e.map_shared(f.clone()))
                .collect()
        };
        match self {
            Self::None => Effect::None,
            Self::Stream(s) => Effect::Stream(s.map(move |a| f(a)).boxed()),
            Self::Merge(v) => Effect::Merge(each(v, &f)),
            Self::Concat(v) => Effect::Concat(each(v, &f)),
            Self::Cancellable { id, effect } => Effect::Cancellable {
                id,
                effect: Box::new(effect.map_shared(f)),
            },
            Self::Debounce { id, delay, effect } => Effect::Debounce {
                id,
                delay,
                effect: Box::new(effect.map_shared(f)),
            },
            Self::Cancel(id) => Effect::Cancel(id),
        }
    }

    fn collect(effects: impl IntoIterator<Item = Self>, group: fn(Vec<Self>) -> Self) -> Self {
        let mut live: Vec<Self> = effects
            .into_iter()
            .filter(|e| !matches!(e, Self::None))
            .collect();
        match live.len() {
            0 => Self::None,
            1 => live.remove(0),
            _ => group(live),
        }
    }
}

#[cfg(test)]
mod tests {
    use futures::executor::block_on;

    use super::*;

    struct Marker;

    fn items(effect: Effect<i32>) -> Vec<i32> {
        match effect {
            Effect::Stream(s) => block_on(s.collect()),
            _ => Vec::new(),
        }
    }

    #[test]
    fn merge_and_concat_drop_none() {
        assert!(matches!(
            Effect::<i32>::merge([Effect::none()]),
            Effect::None
        ));
        assert!(matches!(Effect::<i32>::concat([]), Effect::None));
        let single = Effect::merge([Effect::none(), Effect::run(async { 1 })]);
        assert_eq!(items(single), [1]);
        let two = Effect::concat([Effect::run(async { 1 }), Effect::run(async { 2 })]);
        assert!(matches!(two, Effect::Concat(v) if v.len() == 2));
    }

    #[test]
    fn map_reaches_every_leaf() -> Result<(), &'static str> {
        let id = EffectId::of::<Marker>();
        let tree = Effect::merge([
            Effect::run(async { 1 }).cancellable(id),
            Effect::concat([Effect::run(async { 2 }), Effect::run(async { 3 })])
                .debounce(id, Duration::from_millis(5)),
            Effect::cancel(id),
        ])
        .map(|a| a * 10);
        let Effect::Merge(v) = tree else {
            return Err("merge");
        };
        let Ok([first, second, third]) = <[Effect<i32>; 3]>::try_from(v) else {
            return Err("3 elements");
        };
        let Effect::Cancellable { effect, .. } = first else {
            return Err("cancellable");
        };
        assert_eq!(items(*effect), [10]);
        let Effect::Debounce { effect, delay, .. } = second else {
            return Err("debounce");
        };
        assert_eq!(delay, Duration::from_millis(5));
        let Effect::Concat(leaves) = *effect else {
            return Err("concat");
        };
        let all: Vec<i32> = leaves.into_iter().flat_map(items).collect();
        assert_eq!(all, [20, 30]);
        assert!(matches!(third, Effect::Cancel(c) if c == id));
        Ok(())
    }

    #[test]
    fn ids_differ_by_kind_and_instance() {
        struct Other;
        assert_eq!(EffectId::of::<Marker>(), EffectId::with::<Marker>(0));
        assert_ne!(EffectId::of::<Marker>(), EffectId::with::<Marker>(1));
        assert_ne!(EffectId::of::<Marker>(), EffectId::of::<Other>());
    }
}
