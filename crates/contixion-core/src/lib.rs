//! contixion-core: TCA core. State changes only through `Reducer::reduce`; side effects are
//! `Effect` values.

mod effect;
mod reducer;
mod store;

pub use effect::{Effect, EffectId, EffectNamespace};
pub use reducer::{Combine, Lens, Prism, Reducer, Scope};
pub use store::{EffectRunner, Store};
