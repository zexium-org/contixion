//! ポインタ・活性・フォーカスの状態を、ウィジェットの種類によらず同じ呼び出しで配送する。

/// ホバー・活性・フォーカスをウィジェット状態へ伝える。状態を持たないウィジェットは無視する。
pub trait Interactive {
    fn set_hovered(&mut self, _on: bool) {}
    fn set_active(&mut self, _on: bool) {}
    fn set_focused(&mut self, _on: bool) {}
}

/// `bool` を取る `SetHovered` / `SetActive` / `SetFocused` を持つ `Action` から、`Interactive` を実装する。
///
/// `impl_interactive!(ButtonState, Button, ButtonAction { set_hovered => SetHovered })`
/// は、`ButtonState::set_hovered(on)` を `Button.reduce(state, ButtonAction::SetHovered(on))` に写す。
#[macro_export]
macro_rules! impl_interactive {
    ($state:ty, $reducer:ident, $action:ident { $($method:ident => $variant:ident),+ $(,)? }) => {
        impl $crate::Interactive for $state {
            $(
                fn $method(&mut self, on: bool) {
                    let _ = $crate::__Reducer::reduce(&mut $reducer, self, $action::$variant(on));
                }
            )+
        }
    };
}

#[cfg(test)]
mod tests {
    use contixion_core::{Effect, Reducer};

    use super::Interactive;

    #[derive(Default)]
    struct State {
        hovered: bool,
        active: bool,
    }

    enum Action {
        SetHovered(bool),
        SetActive(bool),
    }

    struct Widget;

    impl Reducer for Widget {
        type State = State;
        type Action = Action;

        fn reduce(&mut self, state: &mut State, action: Action) -> Effect<Action> {
            match action {
                Action::SetHovered(on) => state.hovered = on,
                Action::SetActive(on) => state.active = on,
            }
            Effect::none()
        }
    }

    crate::impl_interactive!(State, Widget, Action {
        set_hovered => SetHovered,
        set_active => SetActive,
    });

    #[test]
    fn declared_methods_reach_the_reducer_and_others_are_ignored() {
        let mut state = State::default();
        state.set_hovered(true);
        state.set_active(true);
        state.set_focused(true);
        assert!(state.hovered && state.active);
        state.set_hovered(false);
        assert!(!state.hovered && state.active);
    }
}
