//! Binds standard appearance and behavior content to widget types via `Showcase` and `Scenario`.

use contixion_widgets::View;
use contixion_widgets::tokens::{Scale, Theme};

use crate::registry;
use crate::schema::{AppearanceTest, BehaviorFailure, BehaviorTest};

pub trait Showcase {
    const COMPONENT: &'static str;

    fn view(app: &AppearanceTest, theme: Theme, scale: Scale) -> View;
}

pub trait Scenario {
    const COMPONENT: &'static str;

    fn run(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>);
}

pub trait Stepper: Sized {
    const COMPONENT: &'static str;

    fn initial() -> Self;

    fn apply(&mut self, step: &str) -> Option<()>;

    fn observe(&self) -> Vec<String>;
}

pub fn run_steps<S: Stepper>(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let fail = |message: String| BehaviorFailure {
        name: b.name.clone(),
        message,
    };
    if !b.initial.is_empty() {
        failures.push(fail("initial is not supported".to_owned()));
        return;
    }
    let mut state = S::initial();
    for step in &b.sequence {
        if state.apply(step).is_none() {
            failures.push(fail(format!("unknown operation: {step}")));
            return;
        }
    }
    let observed = state.observe();
    failures.extend(
        b.expected
            .iter()
            .filter(|expected| !observed.contains(expected))
            .map(|expected| fail(format!("expected: {expected}, actual: {observed:?}"))),
    );
}

pub fn view(component: &str, app: &AppearanceTest, theme: Theme, scale: Scale) -> Option<View> {
    macro_rules! dispatch {
        ($($ty:ty),+ $(,)?) => {
            match component {
                $(<$ty as Showcase>::COMPONENT => Some(<$ty as Showcase>::view(app, theme, scale)),)+
                _ => None,
            }
        };
    }
    registry::with_showcases!(dispatch)
}

pub fn run(component: &str, b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) -> bool {
    macro_rules! dispatch {
        ($($ty:ty),+ $(,)?) => {
            match component {
                $(<$ty as Scenario>::COMPONENT => {
                    <$ty as Scenario>::run(b, failures);
                    true
                })+
                _ => false,
            }
        };
    }
    registry::with_scenarios!(dispatch)
}

macro_rules! scenario_from_stepper {
    ($($ty:ty),+ $(,)?) => {
        $(
            impl $crate::showcase::Scenario for $ty {
                const COMPONENT: &'static str = <$ty as $crate::showcase::Stepper>::COMPONENT;

                fn run(
                    b: &$crate::schema::BehaviorTest,
                    failures: &mut Vec<$crate::schema::BehaviorFailure>,
                ) {
                    $crate::showcase::run_steps::<$ty>(b, failures);
                }
            }
        )+
    };
}

pub(crate) use scenario_from_stepper;
