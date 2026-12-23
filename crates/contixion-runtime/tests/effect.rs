//! Effect 演算 7 種 (none, run, merge, concat, cancellable, debounce, cancel) を仮想時刻で検証する。

use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use contixion_core::{Effect, EffectId, EffectRunner};
use contixion_runtime::{Executor, Manual, Runtime};

struct Slot;
struct Other;

const MS: fn(u64) -> Duration = Duration::from_millis;

struct Harness {
    manual: Manual,
    executor: Executor<Manual>,
    out: Arc<Mutex<Vec<i32>>>,
}

impl Harness {
    fn new() -> Self {
        let manual = Manual::new();
        Self {
            executor: Executor::new(manual.clone()),
            manual,
            out: Arc::default(),
        }
    }

    /// 呼び出し時点から `ms` 後に `value` を送る。待機は最初のポーリングで始まる。
    fn after(&self, ms: u64, value: i32) -> Effect<i32> {
        let manual = self.manual.clone();
        Effect::run(async move {
            manual.sleep(MS(ms)).await;
            value
        })
    }

    fn run(&self, effect: Effect<i32>) {
        let out = self.out.clone();
        self.executor.run(
            effect,
            Arc::new(move |a| out.lock().unwrap_or_else(PoisonError::into_inner).push(a)),
        );
        self.manual.run_until_stalled();
    }

    fn advance(&self, ms: u64) {
        self.manual.advance(MS(ms));
    }

    fn out(&self) -> Vec<i32> {
        self.out
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

#[test]
fn none_emits_nothing_and_registers_nothing() {
    let h = Harness::new();
    h.run(Effect::none());
    h.advance(1000);
    assert_eq!(h.out(), Vec::<i32>::new());
    assert_eq!(h.executor.in_flight(), 0);
}

#[test]
fn run_emits_one_action() {
    let h = Harness::new();
    h.run(Effect::run(async { 7 }));
    assert_eq!(h.out(), [7]);
}

#[test]
fn merge_runs_effects_concurrently() {
    let h = Harness::new();
    h.run(Effect::merge([
        h.after(20, 2),
        h.after(10, 1),
        Effect::run(async { 0 }),
    ]));
    assert_eq!(h.out(), [0]);
    h.advance(10);
    assert_eq!(h.out(), [0, 1]);
    h.advance(10);
    assert_eq!(h.out(), [0, 1, 2]);
}

#[test]
fn concat_starts_the_next_effect_after_the_previous_completes() {
    let h = Harness::new();
    h.run(Effect::concat([h.after(10, 1), h.after(10, 2)]));
    h.advance(10);
    assert_eq!(h.out(), [1]);
    h.advance(9);
    assert_eq!(h.out(), [1]);
    h.advance(1);
    assert_eq!(h.out(), [1, 2]);
}

#[test]
fn cancellable_completes_when_not_cancelled() {
    let h = Harness::new();
    let id = EffectId::of::<Slot>();
    h.run(h.after(10, 1).cancellable(id));
    assert_eq!(h.executor.in_flight(), 1);
    h.advance(10);
    assert_eq!(h.out(), [1]);
    assert_eq!(h.executor.in_flight(), 0);
}

#[test]
fn cancel_stops_effects_registered_under_the_id() {
    let h = Harness::new();
    let id = EffectId::of::<Slot>();
    h.run(h.after(100, 1).cancellable(id));
    h.run(h.after(100, 2).cancellable(id));
    h.advance(50);
    h.run(Effect::cancel(id));
    h.advance(100);
    assert_eq!(h.out(), Vec::<i32>::new());
    assert_eq!(h.executor.in_flight(), 0);
}

#[test]
fn cancel_leaves_other_ids_and_unknown_ids_alone() {
    let h = Harness::new();
    h.run(h.after(100, 1).cancellable(EffectId::of::<Slot>()));
    h.run(h.after(100, 2).cancellable(EffectId::with::<Slot>(1)));
    h.run(h.after(100, 3));
    h.run(Effect::cancel(EffectId::of::<Other>()));
    h.run(Effect::cancel(EffectId::with::<Slot>(1)));
    h.advance(100);
    assert_eq!(h.out(), [1, 3]);
}

#[test]
fn cancel_stops_the_remaining_part_of_a_concat() {
    let h = Harness::new();
    let id = EffectId::of::<Slot>();
    h.run(Effect::concat([h.after(10, 1), h.after(10, 2)]).cancellable(id));
    h.advance(10);
    h.run(Effect::cancel(id));
    h.advance(100);
    assert_eq!(h.out(), [1]);
    assert_eq!(h.executor.in_flight(), 0);
}

#[test]
fn debounce_emits_only_the_last_effect_after_the_delay() {
    let h = Harness::new();
    let id = EffectId::of::<Slot>();
    h.run(Effect::run(async { 1 }).debounce(id, MS(100)));
    h.advance(30);
    h.run(Effect::run(async { 2 }).debounce(id, MS(100)));
    h.advance(30);
    h.run(Effect::run(async { 3 }).debounce(id, MS(100)));
    h.advance(99);
    assert_eq!(h.out(), Vec::<i32>::new());
    h.advance(1);
    assert_eq!(h.out(), [3]);
    assert_eq!(h.executor.in_flight(), 0);
}

#[test]
fn debounce_cancels_an_effect_already_running_under_the_id() {
    let h = Harness::new();
    let id = EffectId::of::<Slot>();
    h.run(h.after(50, 1).debounce(id, MS(10)));
    h.advance(20);
    h.run(Effect::run(async { 2 }).debounce(id, MS(10)));
    h.advance(100);
    assert_eq!(h.out(), [2]);
}

#[test]
fn debounce_can_be_cancelled_while_waiting() {
    let h = Harness::new();
    let id = EffectId::of::<Slot>();
    h.run(Effect::run(async { 1 }).debounce(id, MS(100)));
    h.advance(50);
    h.run(Effect::cancel(id));
    h.advance(100);
    assert_eq!(h.out(), Vec::<i32>::new());
}

#[test]
fn debounce_ids_are_independent() {
    let h = Harness::new();
    h.run(Effect::run(async { 1 }).debounce(EffectId::with::<Slot>(1), MS(10)));
    h.run(Effect::run(async { 2 }).debounce(EffectId::with::<Slot>(2), MS(10)));
    h.advance(10);
    let mut out = h.out();
    out.sort_unstable();
    assert_eq!(out, [1, 2]);
}

#[test]
fn cancel_all_stops_every_task_and_the_executor_stays_usable() {
    let h = Harness::new();
    h.run(h.after(100, 1).cancellable(EffectId::of::<Slot>()));
    h.run(h.after(100, 2));
    h.run(Effect::run(async { 3 }).debounce(EffectId::of::<Other>(), MS(100)));
    assert_eq!(h.executor.in_flight(), 2);
    assert_eq!(h.executor.task_count(), 3);

    h.executor.cancel_all();
    assert_eq!(h.executor.in_flight(), 0);
    assert_eq!(h.executor.task_count(), 0);
    h.advance(200);
    assert_eq!(h.out(), Vec::<i32>::new());

    h.run(Effect::run(async { 4 }));
    assert_eq!(h.out(), [4]);
    assert_eq!(h.executor.task_count(), 0);
}

#[test]
fn shutdown_stops_every_task_and_rejects_later_runs() {
    let h = Harness::new();
    h.run(h.after(100, 1).cancellable(EffectId::of::<Slot>()));
    h.run(h.after(100, 2));

    h.executor.shutdown();
    assert!(h.executor.is_shutdown());
    assert_eq!(h.executor.in_flight(), 0);
    assert_eq!(h.executor.task_count(), 0);

    h.run(h.after(10, 3).cancellable(EffectId::of::<Slot>()));
    h.run(Effect::run(async { 4 }));
    h.advance(200);
    assert_eq!(h.out(), Vec::<i32>::new());
    assert_eq!(h.executor.in_flight(), 0);
    assert_eq!(h.executor.task_count(), 0);

    h.executor.shutdown();
}

#[test]
fn dropping_the_last_executor_clone_stops_tasks() {
    let manual = Manual::new();
    let out = Arc::new(Mutex::new(Vec::new()));
    let sink = |out: &Arc<Mutex<Vec<i32>>>| {
        let out = out.clone();
        Arc::new(move |a| out.lock().unwrap_or_else(PoisonError::into_inner).push(a))
    };
    let after = |manual: &Manual, ms: u64, value: i32| {
        let manual = manual.clone();
        Effect::run(async move {
            manual.sleep(MS(ms)).await;
            value
        })
    };

    let executor = Executor::new(manual.clone());
    let clone = executor.clone();
    executor.run(after(&manual, 100, 1), sink(&out));
    manual.run_until_stalled();
    // clone の片方を drop しても止まらない。
    drop(clone);
    manual.advance(MS(100));
    assert_eq!(*out.lock().unwrap_or_else(PoisonError::into_inner), [1]);

    executor.run(
        after(&manual, 100, 2).cancellable(EffectId::of::<Slot>()),
        sink(&out),
    );
    executor.run(after(&manual, 100, 3), sink(&out));
    manual.run_until_stalled();
    drop(executor);
    manual.advance(MS(200));
    assert_eq!(*out.lock().unwrap_or_else(PoisonError::into_inner), [1]);
}

#[test]
fn direct_runs_in_distinct_namespaces_do_not_collide() {
    use contixion_core::EffectNamespace;

    let h = Harness::new();
    let first = EffectNamespace::new();
    let second = EffectNamespace::new();
    let id = EffectId::of::<Slot>();
    let sink = |h: &Harness| {
        let out = h.out.clone();
        Arc::new(move |a| out.lock().unwrap_or_else(PoisonError::into_inner).push(a))
            as Arc<dyn Fn(i32) + Send + Sync>
    };
    h.executor.run_namespaced(
        first,
        Effect::run(async { 1 }).debounce(id, MS(100)),
        sink(&h),
    );
    h.executor.run_namespaced(
        second,
        Effect::run(async { 2 }).debounce(id, MS(100)),
        sink(&h),
    );
    h.manual.run_until_stalled();
    assert_eq!(h.executor.in_flight(), 2);

    // 片方の名前空間を終了しても、もう片方は残る。
    h.executor.shutdown_namespace(first);
    assert_eq!(h.executor.in_flight(), 1);
    h.advance(100);
    assert_eq!(h.out(), [2]);

    // 終了した名前空間への実行は捨てられる。
    h.executor
        .run_namespaced(first, Effect::run(async { 3 }), sink(&h));
    h.advance(100);
    assert_eq!(h.out(), [2]);
}
