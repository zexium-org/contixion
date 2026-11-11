//! contixion-core: TCA コア。
//!
//! State / Action / Reducer / Effect / Store。

use std::marker::PhantomData;

/// TCA Reducer トレイト。
///
/// `State` は `Clone + PartialEq` を要求する。
/// `reduce` は `(&mut State, Action) -> Effect`。
pub trait Reducer {
    type State: Clone + PartialEq;
    type Action;
    type Effect;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Self::Effect;
}

/// 子 Reducer を合成するための Scope。
pub struct Scope<Parent, Child, Lens, Prism> {
    _parent: PhantomData<Parent>,
    _child: PhantomData<Child>,
    lens: Lens,
    prism: Prism,
}

impl<Parent, Child, Lens, Prism> Scope<Parent, Child, Lens, Prism>
where
    Lens: Fn(&Parent) -> &Child,
    Prism: Fn(Child) -> Parent,
{
    pub fn new(lens: Lens, prism: Prism) -> Self {
        Self {
            _parent: PhantomData,
            _child: PhantomData,
            lens,
            prism,
        }
    }
}
