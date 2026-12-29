//! `SplitView` ウィジェット。

use crate::common::resolve_color_or;
use crate::tokens::{Scale, Theme, TokenName, TokenValue, resolve, token_by_name};
use accesskit::Role;
use contixion_core::{Effect, Reducer};

#[derive(Debug, Clone, PartialEq)]
pub struct SplitViewState {
    pub position: f32,
    pub horizontal: bool,
    pub resizable: bool,
    pub focused: bool,
}

impl Default for SplitViewState {
    fn default() -> Self {
        Self {
            position: 0.5,
            horizontal: true,
            resizable: true,
            focused: false,
        }
    }
}

impl SplitViewState {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub const fn with_position(mut self, position: f32) -> Self {
        self.position = position.clamp(0.0, 1.0);
        self
    }

    #[must_use]
    pub const fn with_horizontal(mut self, horizontal: bool) -> Self {
        self.horizontal = horizontal;
        self
    }

    #[must_use]
    pub const fn with_resizable(mut self, resizable: bool) -> Self {
        self.resizable = resizable;
        self
    }

    #[must_use]
    pub fn border_width_200(&self, scale: Scale) -> f32 {
        match resolve(TokenName::BorderWidth200, Theme::Light, scale) {
            Some(TokenValue::Length(v)) => v,
            _ => 2.0,
        }
    }

    #[must_use]
    pub fn border_width_400(&self, scale: Scale) -> f32 {
        match resolve(TokenName::BorderWidth400, Theme::Light, scale) {
            Some(TokenValue::Length(v)) => v,
            _ => 4.0,
        }
    }

    #[must_use]
    pub(crate) fn focus_color(theme: Theme, scale: Scale) -> [f32; 4] {
        resolve_color_or(
            Some(TokenName::FocusIndicatorColor),
            theme,
            scale,
            [0.29, 0.46, 1.0, 1.0],
        )
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::Splitter
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum SplitViewAction {
    SetPosition(f32),
    SetFocused(bool),
}

pub struct SplitView;

contixion_widgets_core::impl_interactive!(SplitViewState, SplitView, SplitViewAction {
    set_focused => SetFocused,
});

impl Reducer for SplitView {
    type State = SplitViewState;
    type Action = SplitViewAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            SplitViewAction::SetPosition(pos) => {
                if state.resizable {
                    state.position = pos.clamp(0.0, 1.0);
                }
            }
            SplitViewAction::SetFocused(f) => {
                state.focused = f;
            }
        }
        Effect::none()
    }
}

use crate::view::{self, View};

impl SplitViewState {
    /// `size` の面を `position` で 2 分割し、`panes` を余白なしで置く。区切り線の太さは `bar`。
    #[must_use]
    pub fn view_sized(
        &self,
        theme: Theme,
        scale: Scale,
        [width, height]: [f32; 2],
        bar: f32,
        [before, after]: [View; 2],
    ) -> View {
        let stacked = self.horizontal;
        let main = if stacked { height } else { width };
        let first = self.position.clamp(0.0, 1.0) * (main - bar).max(0.0);
        let color = if self.focused {
            Self::focus_color(theme, scale)
        } else {
            view::gray(300, theme, scale)
        };
        let sized = |v: View, length: f32| {
            if stacked {
                v.size(width, length)
            } else {
                v.size(length, height)
            }
        };
        let root = if stacked { View::column() } else { View::row() };
        root.size(width, height)
            .with(sized(before, first))
            .with(sized(View::boxed().fill(color), bar))
            .with(sized(after, (main - bar - first).max(0.0)))
    }

    /// `panes` の先頭 2 要素を 2 つのペインへ入れる。`horizontal` が真ならペインを縦に積む。
    #[must_use]
    pub fn view_with(&self, theme: Theme, scale: Scale, panes: Vec<View>) -> View {
        const LENGTH: f32 = 320.0;
        const BREADTH: f32 = 120.0;
        let bar = self.border_width_200(scale);
        let stacked = self.horizontal;
        let main = if stacked { BREADTH } else { LENGTH };
        let first = self.position.clamp(0.0, 1.0) * (main - bar);
        let color = if self.focused {
            Self::focus_color(theme, scale)
        } else {
            view::gray(300, theme, scale)
        };
        let pane = resolve_color_or(
            token_by_name("background-layer-1-color"),
            theme,
            scale,
            [0.97; 4],
        );
        let mut panes = panes.into_iter();
        let sized = |v: View, length: f32| {
            if stacked {
                v.size(LENGTH, length)
            } else {
                v.size(length, BREADTH)
            }
        };
        let root = if stacked { View::column() } else { View::row() };
        root.with(sized(
            View::boxed()
                .fill(pane)
                .pad_all(12.0)
                .with_all(panes.next()),
            first,
        ))
        .with(sized(View::boxed().fill(color), bar))
        .with(sized(
            View::boxed()
                .fill(pane)
                .pad_all(12.0)
                .with_all(panes.next()),
            main - bar - first,
        ))
    }

    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        self.view_with(theme, scale, Vec::new())
    }
}
