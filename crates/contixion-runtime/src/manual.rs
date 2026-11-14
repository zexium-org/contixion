use std::cmp::{Ordering, Reverse};
use std::collections::{BinaryHeap, VecDeque};
use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};
use std::task::{Context, Poll, Waker};
use std::time::Duration;

use futures::future::BoxFuture;
use futures::task::{ArcWake, waker_ref};

use crate::Runtime;

struct Timer {
    at: Duration,
    seq: u64,
    waker: Waker,
}

impl PartialEq for Timer {
    fn eq(&self, other: &Self) -> bool {
        (self.at, self.seq) == (other.at, other.seq)
    }
}

impl Eq for Timer {}

impl PartialOrd for Timer {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Timer {
    fn cmp(&self, other: &Self) -> Ordering {
        (self.at, self.seq).cmp(&(other.at, other.seq))
    }
}

#[derive(Default)]
struct Shared {
    now: Duration,
    seq: u64,
    ready: VecDeque<Arc<Task>>,
    timers: BinaryHeap<Reverse<Timer>>,
}

struct Task {
    future: Mutex<Option<BoxFuture<'static, ()>>>,
    shared: Weak<Mutex<Shared>>,
}

impl ArcWake for Task {
    fn wake_by_ref(task: &Arc<Self>) {
        if let Some(shared) = task.shared.upgrade() {
            lock(&shared).ready.push_back(task.clone());
        }
    }
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

struct Sleep {
    shared: Arc<Mutex<Shared>>,
    at: Duration,
}

impl Future for Sleep {
    type Output = ();

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        let mut shared = lock(&self.shared);
        if shared.now >= self.at {
            return Poll::Ready(());
        }
        let seq = shared.seq;
        shared.seq += 1;
        shared.timers.push(Reverse(Timer {
            at: self.at,
            seq,
            waker: cx.waker().clone(),
        }));
        Poll::Pending
    }
}

/// 仮想時刻で進む単一スレッドの `Runtime`。`run_until_stalled` / `advance` を呼んだスレッドだけがタスクを実行する。
#[derive(Clone, Default)]
pub struct Manual {
    shared: Arc<Mutex<Shared>>,
}

impl Manual {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn now(&self) -> Duration {
        lock(&self.shared).now
    }

    /// 起床済みのタスクを全て進める。時刻は進めない。
    pub fn run_until_stalled(&self) {
        loop {
            let Some(task) = lock(&self.shared).ready.pop_front() else {
                break;
            };
            let Some(mut future) = lock(&task.future).take() else {
                continue;
            };
            let waker = waker_ref(&task);
            let mut cx = Context::from_waker(&waker);
            if future.as_mut().poll(&mut cx).is_pending() {
                *lock(&task.future) = Some(future);
            }
        }
    }

    /// 時刻を `duration` 進める。期限が来た順にタイマーを起こし、起こすたびに `run_until_stalled` を行う。
    pub fn advance(&self, duration: Duration) {
        let target = self.now() + duration;
        loop {
            self.run_until_stalled();
            let due = {
                let mut shared = lock(&self.shared);
                match shared.timers.peek() {
                    Some(Reverse(timer)) if timer.at <= target => {
                        shared.timers.pop().map(|Reverse(timer)| timer)
                    }
                    _ => None,
                }
            };
            let Some(timer) = due else { break };
            {
                let mut shared = lock(&self.shared);
                shared.now = shared.now.max(timer.at);
            }
            timer.waker.wake();
        }
        lock(&self.shared).now = target;
    }
}

impl Runtime for Manual {
    fn spawn(&self, task: BoxFuture<'static, ()>) {
        let task = Arc::new(Task {
            future: Mutex::new(Some(task)),
            shared: Arc::downgrade(&self.shared),
        });
        lock(&self.shared).ready.push_back(task);
    }

    fn sleep(&self, duration: Duration) -> BoxFuture<'static, ()> {
        let at = self.now() + duration;
        Box::pin(Sleep {
            shared: self.shared.clone(),
            at,
        })
    }
}
