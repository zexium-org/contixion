//! contixion-runtime: `Effect` の実行とキャンセル。
//!
//! `Executor` が `Effect` の木を解釈する。タスクの起動と時刻待ちは `Runtime` が担う。
//! - `Manual`: 仮想時刻で決定的に進める単一スレッドの実装。単体テストとヘッドレス実行に使う。
//! - `Tokio` (feature `tokio`): tokio の `Handle` を使う実装。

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

    /// 呼び出し時点から `duration` 後に完了する Future を返す。
    fn sleep(&self, duration: Duration) -> BoxFuture<'static, ()>;
}
