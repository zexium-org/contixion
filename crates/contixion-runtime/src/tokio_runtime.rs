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

    /// Only usable inside a tokio context.
    #[must_use]
    pub fn current() -> Self {
        Self(Handle::current())
    }
}

impl Runtime for Tokio {
    fn spawn(&self, task: BoxFuture<'static, ()>) {
        self.0.spawn(task);
    }

    /// Timers register with the current runtime, and this is called from the UI thread, so `enter`
    /// first.
    fn sleep(&self, duration: Duration) -> BoxFuture<'static, ()> {
        let _entered = self.0.enter();
        Box::pin(tokio::time::sleep(duration))
    }
}
