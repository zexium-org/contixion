//! contixion-core: TCA コア。
//!
//! 変更経路は `Reducer::reduce` のみ。副作用は `Effect` の値で返し、実行は `EffectRunner` が行う。

mod effect;
mod reducer;
mod store;

pub use effect::{Effect, EffectId, EffectNamespace};
pub use reducer::{Combine, Lens, Prism, Reducer, Scope};
pub use store::{EffectRunner, Store};
