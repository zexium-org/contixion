use std::time::Duration;

use futures::future::BoxFuture;
use tokio::runtime::Handle;

use crate::Runtime;

pub struct Tokio(Handle);

impl Tokio {
    #[must_use]
    pub const fn new(handle: Handle) -> Self {
        Self(handle)
    }

    /// 呼び出しスレッドが tokio のコンテキスト内にあるときだけ使える。
    #[must_use]
    pub fn current() -> Self {
        Self(Handle::current())
    }
}

impl Runtime for Tokio {
    fn spawn(&self, task: BoxFuture<'static, ()>) {
        self.0.spawn(task);
    }

    /// タイマーは作成時に現在のランタイムへ登録される。UI スレッドから呼ばれるため、`enter` してから作る。
    fn sleep(&self, duration: Duration) -> BoxFuture<'static, ()> {
        let _entered = self.0.enter();
        Box::pin(tokio::time::sleep(duration))
    }
}
