#![cfg(feature = "tokio")]
//! `Tokio` 実装の疎通。実時間を使うため、待機時間に十分な余裕を取る。

use std::error::Error;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use contixion_core::{Effect, EffectId, EffectRunner};
use contixion_runtime::{Executor, Tokio};

struct Slot;

#[test]
fn debounce_emits_only_the_last_effect_on_tokio() -> Result<(), Box<dyn Error>> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_time()
        .build()?;
    let executor = Executor::new(Tokio::new(runtime.handle().clone()));
    let out = Arc::new(Mutex::new(Vec::new()));
    let id = EffectId::of::<Slot>();
    for value in 1..=3 {
        let sink = out.clone();
        executor.run(
            Effect::run(async move { value }).debounce(id, Duration::from_millis(50)),
            Arc::new(move |a| sink.lock().unwrap_or_else(PoisonError::into_inner).push(a)),
        );
    }
    runtime.block_on(async { tokio::time::sleep(Duration::from_millis(400)).await });
    assert_eq!(*out.lock().unwrap_or_else(PoisonError::into_inner), [3]);
    assert_eq!(executor.in_flight(), 0);
    Ok(())
}
