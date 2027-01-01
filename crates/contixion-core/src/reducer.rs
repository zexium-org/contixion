use crate::{Effect, EffectNamespace};

pub trait Reducer {
    type State;
    type Action: Send + 'static;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action>;

    fn combine<B>(self, other: B) -> Combine<Self, B>
    where
        Self: Sized,
        Self::Action: Clone,
        B: Reducer<State = Self::State, Action = Self::Action>,
    {
        Combine(self, other)
    }
}

pub struct Lens<P, C> {
    get: fn(&mut P) -> &mut C,
}

impl<P, C> Lens<P, C> {
    pub const fn new(get: fn(&mut P) -> &mut C) -> Self {
        Self { get }
    }

    pub fn get<'a>(&self, parent: &'a mut P) -> &'a mut C {
        (self.get)(parent)
    }
}

impl<P, C> Clone for Lens<P, C> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<P, C> Copy for Lens<P, C> {}

pub struct Prism<P, C> {
    extract: fn(P) -> Result<C, P>,
    embed: fn(C) -> P,
}

impl<P, C> Prism<P, C> {
    pub const fn new(extract: fn(P) -> Result<C, P>, embed: fn(C) -> P) -> Self {
        Self { extract, embed }
    }

    pub fn extract(&self, parent: P) -> Result<C, P> {
        (self.extract)(parent)
    }

    pub fn embed(&self, child: C) -> P {
        (self.embed)(child)
    }
}

impl<P, C> Clone for Prism<P, C> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<P, C> Copy for Prism<P, C> {}

/// Lifts a child reducer into the parent's `State` and `Action`.
/// Each instance has its own effect namespace, so cancel children through their own actions,
/// and keep the same instance while its effects may need cancelling.
pub struct Scope<PS, PA, C: Reducer> {
    child: C,
    state: Lens<PS, C::State>,
    action: Prism<PA, C::Action>,
    namespace: EffectNamespace,
}

impl<PS, PA, C: Reducer> Scope<PS, PA, C> {
    pub fn new(child: C, state: Lens<PS, C::State>, action: Prism<PA, C::Action>) -> Self {
        Self {
            child,
            state,
            action,
            namespace: EffectNamespace::new(),
        }
    }

    pub const fn namespace(&self) -> EffectNamespace {
        self.namespace
    }
}

impl<PS, PA, C> Reducer for Scope<PS, PA, C>
where
    C: Reducer,
    PA: Send + 'static,
{
    type State = PS;
    type Action = PA;

    fn reduce(&mut self, state: &mut PS, action: PA) -> Effect<PA> {
        match self.action.extract(action) {
            Ok(child_action) => {
                let action = self.action;
                self.child
                    .reduce(self.state.get(state), child_action)
                    .namespaced(self.namespace)
                    .map(move |a| action.embed(a))
            }
            Err(_) => Effect::none(),
        }
    }
}

/// Has no namespace of its own: combined reducers share the `Store`'s. Use `Scope` to separate
/// them.
pub struct Combine<A, B>(A, B);

impl<A, B> Reducer for Combine<A, B>
where
    A: Reducer,
    A::Action: Clone,
    B: Reducer<State = A::State, Action = A::Action>,
{
    type State = A::State;
    type Action = A::Action;

    fn reduce(&mut self, state: &mut A::State, action: A::Action) -> Effect<A::Action> {
        let first = self.0.reduce(state, action.clone());
        let second = self.1.reduce(state, action);
        Effect::merge([first, second])
    }
}

#[cfg(test)]
mod tests {
    use futures::StreamExt;
    use futures::executor::block_on;

    use super::*;
    use crate::EffectId;

    #[derive(Clone, PartialEq, Debug, Default)]
    struct Counter {
        value: i32,
    }

    #[derive(Debug, PartialEq)]
    enum CounterAction {
        Add(i32),
        AddLater(i32),
    }

    struct CounterReducer;

    impl Reducer for CounterReducer {
        type State = Counter;
        type Action = CounterAction;

        fn reduce(&mut self, state: &mut Counter, action: CounterAction) -> Effect<CounterAction> {
            match action {
                CounterAction::Add(n) => {
                    state.value += n;
                    Effect::none()
                }
                CounterAction::AddLater(n) => Effect::run(async move { CounterAction::Add(n) }),
            }
        }
    }

    #[derive(Clone, PartialEq, Debug, Default)]
    struct Parent {
        left: Counter,
        right: Counter,
        child_actions: u32,
    }

    #[derive(Clone, Debug, PartialEq)]
    enum ParentAction {
        Left(i32),
        LeftLater(i32),
        Right(i32),
        LeftTimer(TimerAction),
        RightTimer(TimerAction),
        Reset,
    }

    struct Slot;

    #[derive(Clone, Debug, PartialEq)]
    enum TimerAction {
        Start,
        Stop,
        Fired,
    }

    struct TimerReducer;

    impl Reducer for TimerReducer {
        type State = Counter;
        type Action = TimerAction;

        fn reduce(&mut self, _state: &mut Counter, action: TimerAction) -> Effect<TimerAction> {
            match action {
                TimerAction::Start => {
                    Effect::run(async { TimerAction::Fired }).cancellable(EffectId::of::<Slot>())
                }
                TimerAction::Stop => Effect::cancel(EffectId::of::<Slot>()),
                TimerAction::Fired => Effect::none(),
            }
        }
    }

    fn timer_scope(
        extract: fn(ParentAction) -> Result<TimerAction, ParentAction>,
        embed: fn(TimerAction) -> ParentAction,
        lens: Lens<Parent, Counter>,
    ) -> Scope<Parent, ParentAction, TimerReducer> {
        Scope::new(TimerReducer, lens, Prism::new(extract, embed))
    }

    fn left() -> Scope<Parent, ParentAction, CounterReducer> {
        Scope::new(
            CounterReducer,
            Lens::new(|p| &mut p.left),
            Prism::new(
                |a| match a {
                    ParentAction::Left(n) => Ok(CounterAction::Add(n)),
                    ParentAction::LeftLater(n) => Ok(CounterAction::AddLater(n)),
                    other => Err(other),
                },
                |c| match c {
                    CounterAction::Add(n) => ParentAction::Left(n),
                    CounterAction::AddLater(n) => ParentAction::LeftLater(n),
                },
            ),
        )
    }

    fn right() -> Scope<Parent, ParentAction, CounterReducer> {
        Scope::new(
            CounterReducer,
            Lens::new(|p| &mut p.right),
            Prism::new(
                |a| match a {
                    ParentAction::Right(n) => Ok(CounterAction::Add(n)),
                    other => Err(other),
                },
                |c| match c {
                    CounterAction::Add(n) | CounterAction::AddLater(n) => ParentAction::Right(n),
                },
            ),
        )
    }

    struct Observer;

    impl Reducer for Observer {
        type State = Parent;
        type Action = ParentAction;

        fn reduce(&mut self, state: &mut Parent, action: ParentAction) -> Effect<ParentAction> {
            match action {
                ParentAction::Reset => *state = Parent::default(),
                _ => state.child_actions += 1,
            }
            Effect::none()
        }
    }

    #[test]
    fn scope_routes_child_actions_to_the_lensed_state() {
        let mut scope = left();
        let mut state = Parent::default();
        scope.reduce(&mut state, ParentAction::Left(3));
        scope.reduce(&mut state, ParentAction::Left(4));
        assert_eq!(state.left.value, 7);
        assert_eq!(state.right.value, 0);
    }

    #[test]
    fn scope_ignores_actions_of_other_children() {
        let mut scope = left();
        let mut state = Parent::default();
        let effect = scope.reduce(&mut state, ParentAction::Right(5));
        assert!(matches!(effect, Effect::None));
        assert_eq!(state, Parent::default());
    }

    #[test]
    fn scope_embeds_child_effect_actions() -> Result<(), &'static str> {
        let mut scope = left();
        let mut state = Parent::default();
        let Effect::Stream(stream) = scope.reduce(&mut state, ParentAction::LeftLater(9)) else {
            return Err("stream");
        };
        let out: Vec<ParentAction> = block_on(stream.collect());
        assert_eq!(out, [ParentAction::Left(9)]);
        assert_eq!(state, Parent::default());
        Ok(())
    }

    #[test]
    fn combine_runs_every_reducer_in_order_with_the_same_action() {
        let mut root = left().combine(right()).combine(Observer);
        let mut state = Parent::default();
        root.reduce(&mut state, ParentAction::Left(2));
        root.reduce(&mut state, ParentAction::Right(5));
        assert_eq!(state.left.value, 2);
        assert_eq!(state.right.value, 5);
        assert_eq!(state.child_actions, 2);
        root.reduce(&mut state, ParentAction::Reset);
        assert_eq!(state, Parent::default());
    }

    #[test]
    fn two_scopes_of_the_same_child_get_distinct_namespaces() -> Result<(), &'static str> {
        let mut left = timer_scope(
            |a| match a {
                ParentAction::LeftTimer(t) => Ok(t),
                other => Err(other),
            },
            ParentAction::LeftTimer,
            Lens::new(|p| &mut p.left),
        );
        let mut right = timer_scope(
            |a| match a {
                ParentAction::RightTimer(t) => Ok(t),
                other => Err(other),
            },
            ParentAction::RightTimer,
            Lens::new(|p| &mut p.right),
        );
        assert_ne!(left.namespace(), right.namespace());
        let mut state = Parent::default();
        let Effect::Cancellable { id: left_id, .. } =
            left.reduce(&mut state, ParentAction::LeftTimer(TimerAction::Start))
        else {
            return Err("left cancellable");
        };
        let Effect::Cancellable { id: right_id, .. } =
            right.reduce(&mut state, ParentAction::RightTimer(TimerAction::Start))
        else {
            return Err("right cancellable");
        };
        assert_ne!(left_id, right_id);
        assert_eq!(left_id.namespace(), left.namespace());
        assert_eq!(right_id.namespace(), right.namespace());
        let Effect::Cancel(cancel) =
            left.reduce(&mut state, ParentAction::LeftTimer(TimerAction::Stop))
        else {
            return Err("cancel");
        };
        assert_eq!(cancel, left_id);
        assert_ne!(cancel, right_id);
        Ok(())
    }

    #[test]
    fn nested_scope_keeps_the_innermost_namespace() -> Result<(), &'static str> {
        let inner = timer_scope(
            |a| match a {
                ParentAction::LeftTimer(t) => Ok(t),
                other => Err(other),
            },
            ParentAction::LeftTimer,
            Lens::new(|p| &mut p.left),
        );
        let inner_namespace = inner.namespace();
        let mut outer = Scope::new(
            inner,
            Lens::new(|p: &mut Parent| p),
            Prism::new(Ok, |a: ParentAction| a),
        );
        assert_ne!(outer.namespace(), inner_namespace);
        let mut state = Parent::default();
        let Effect::Cancellable { id, .. } =
            outer.reduce(&mut state, ParentAction::LeftTimer(TimerAction::Start))
        else {
            return Err("cancellable");
        };
        assert_eq!(id.namespace(), inner_namespace);
        Ok(())
    }

    #[test]
    fn combine_merges_effects() {
        let mut root = left().combine(Observer);
        let mut state = Parent::default();
        let effect = root.reduce(&mut state, ParentAction::LeftLater(1));
        assert!(matches!(effect, Effect::Stream(_)));
    }
}
