//! 部品の外観と挙動の標準内容を、部品の型へ結び付ける。
//!
//! 部品は `Showcase` (外観) と `Scenario` (挙動) を実装し、`view`・`run` の登録表へ型を並べる。
//! 登録表の型は trait 境界で検査され、実装のない型を並べるとコンパイルできない。

use contixion_widgets::View;
use contixion_widgets::tokens::{Scale, Theme};

use crate::registry;
use crate::schema::{AppearanceTest, BehaviorFailure, BehaviorTest};

/// 外観テストの標準内容。
pub trait Showcase {
    /// 仕様表の `meta.component`。
    const COMPONENT: &'static str;

    fn view(app: &AppearanceTest, theme: Theme, scale: Scale) -> View;
}

/// 挙動テストの標準内容。
pub trait Scenario {
    /// 仕様表の `meta.component`。
    const COMPONENT: &'static str;

    fn run(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>);
}

/// 操作列を状態へ適用し、観測値の文字列 (`名前=値`) を期待値と照合する `Scenario`。
pub trait Stepper: Sized {
    /// 仕様表の `meta.component`。
    const COMPONENT: &'static str;

    fn initial() -> Self;

    /// 操作 1 件を適用する。未知の操作は `None`。
    fn apply(&mut self, step: &str) -> Option<()>;

    fn observe(&self) -> Vec<String>;
}

/// `Stepper` の操作列を実行して期待値と照合する。
pub fn run_steps<S: Stepper>(b: &BehaviorTest, failures: &mut Vec<BehaviorFailure>) {
    let fail = |message: String| BehaviorFailure {
        name: b.name.clone(),
        message,
    };
    if !b.initial.is_empty() {
        failures.push(fail("initial は未対応".to_owned()));
        return;
    }
    let mut state = S::initial();
    for step in &b.sequence {
        if state.apply(step).is_none() {
            failures.push(fail(format!("未知の操作: {step}")));
            return;
        }
    }
    let observed = state.observe();
    failures.extend(
        b.expected
            .iter()
            .filter(|expected| !observed.contains(expected))
            .map(|expected| fail(format!("期待値: {expected}, 実際: {observed:?}"))),
    );
}

/// 登録済みの部品の外観を返す。未登録は `None`。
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

/// 登録済みの部品の挙動を実行する。未登録は `false`。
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

/// `Stepper` を実装する型へ、`run_steps` で実行する `Scenario` を与える。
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
