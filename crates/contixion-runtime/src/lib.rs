//! contixion-runtime: runs and cancels `Effect`s. `Executor` interprets the tree; `Runtime` spawns
//! and sleeps.

use std::time::Duration;

use futures::future::BoxFuture;

mod executor;
mod manual;
#[cfg(feature = "tokio")]
mod tokio_runtime;

pub use executor::Executor;
pub use manual::Manual;
#[cfg(feature = "tokio")]
pub use tokio_runtime::Tokio;

pub trait Runtime: Send + Sync + 'static {
    fn spawn(&self, task: BoxFuture<'static, ()>);

    fn sleep(&self, duration: Duration) -> BoxFuture<'static, ()>;
}
