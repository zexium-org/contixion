use contixion_core::{Effect, Reducer, Scope};
use contixion_macros::{Lens, Prism};

#[derive(Clone, PartialEq, Debug, Default)]
struct Counter(i32);

#[derive(Debug, PartialEq)]
enum CounterAction {
    Add(i32),
}

struct CounterReducer;

impl Reducer for CounterReducer {
    type State = Counter;
    type Action = CounterAction;

    fn reduce(&mut self, state: &mut Counter, action: CounterAction) -> Effect<CounterAction> {
        let CounterAction::Add(n) = action;
        state.0 += n;
        Effect::none()
    }
}

#[derive(Clone, PartialEq, Debug, Default, Lens)]
struct Panel {
    left: Counter,
    right: Counter,
    title: String,
}

#[expect(
    dead_code,
    reason = "Moved and Pair are variants Prism does not support, never constructed"
)]
#[derive(Debug, PartialEq, Prism)]
enum PanelAction {
    Left(CounterAction),
    Right(CounterAction),
    HoverChanged(bool),
    Reset,
    Moved { x: i32, y: i32 },
    Pair(i32, i32),
}

#[test]
fn derived_lens_and_prism_compose_with_scope() {
    let mut left = Scope::new(
        CounterReducer,
        Panel::left_lens(),
        PanelAction::left_prism(),
    );
    let mut right = Scope::new(
        CounterReducer,
        Panel::right_lens(),
        PanelAction::right_prism(),
    );
    let mut state = Panel::default();
    left.reduce(&mut state, PanelAction::Left(CounterAction::Add(3)));
    right.reduce(&mut state, PanelAction::Right(CounterAction::Add(5)));
    left.reduce(&mut state, PanelAction::Right(CounterAction::Add(100)));
    assert_eq!((state.left.0, state.right.0), (3, 5));
}

#[test]
fn derived_lens_reaches_every_named_field() {
    let mut state = Panel::default();
    Panel::title_lens().get(&mut state).push_str("neoutl");
    assert_eq!(state.title, "neoutl");
}

#[test]
fn derived_prism_handles_only_single_field_variants() {
    let prism = PanelAction::hover_changed_prism();
    assert_eq!(prism.embed(true), PanelAction::HoverChanged(true));
    assert!(matches!(
        prism.extract(PanelAction::HoverChanged(false)),
        Ok(false)
    ));
    assert!(matches!(
        prism.extract(PanelAction::Reset),
        Err(PanelAction::Reset)
    ));
}

#[derive(Debug, PartialEq, Prism)]
enum Wrapper<T> {
    Inner(T),
}

#[derive(Default, Lens)]
struct Holder<T> {
    value: T,
}

#[test]
fn derives_support_generics_and_single_variant_enums() {
    let prism = Wrapper::<u8>::inner_prism();
    assert_eq!(prism.embed(4), Wrapper::Inner(4));
    assert!(matches!(prism.extract(Wrapper::Inner(9)), Ok(9)));
    let mut holder = Holder::<u8>::default();
    *Holder::<u8>::value_lens().get(&mut holder) = 6;
    assert_eq!(holder.value, 6);
}
