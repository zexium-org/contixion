//! Overlay ウィジェット (SWC 準拠)。

use crate::tokens::{Scale, Theme, TokenName, token_by_name};
use accesskit::Role;
use contixion_core::{Effect, Reducer};

use crate::common::{resolve_color_or, resolve_length_or};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OverlayState {
    pub open: bool,
    pub modal: bool,
    pub receive_focus: bool,
}

impl Default for OverlayState {
    fn default() -> Self {
        Self {
            open: false,
            modal: false,
            receive_focus: true,
        }
    }
}

impl OverlayState {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub const fn with_open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    #[must_use]
    pub const fn with_modal(mut self, modal: bool) -> Self {
        self.modal = modal;
        self
    }

    #[must_use]
    pub const fn with_receive_focus(mut self, receive_focus: bool) -> Self {
        self.receive_focus = receive_focus;
        self
    }

    #[must_use]
    pub fn background_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        resolve_color_or(
            Some(TokenName::OverlayColor),
            theme,
            scale,
            [0.0, 0.0, 0.0, 0.4],
        )
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::Window
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OverlayAction {
    Open,
    Close,
    Toggle,
}

#[derive(Debug, Default, Clone, Copy)]
pub struct Overlay;

impl Reducer for Overlay {
    type State = OverlayState;
    type Action = OverlayAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            OverlayAction::Open => {
                state.open = true;
            }
            OverlayAction::Close => {
                state.open = false;
            }
            OverlayAction::Toggle => {
                state.open = !state.open;
            }
        }
        Effect::none()
    }
}

use crate::view::{self, View};

impl OverlayState {
    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        if !self.open {
            return View::empty();
        }
        View::boxed()
            .size(view::PREVIEW[0], view::PREVIEW[1])
            .fill({
                let [r, g, b, _] = self.background_color(theme, scale);
                [
                    r,
                    g,
                    b,
                    resolve_length_or(token_by_name("overlay-opacity"), theme, scale, 0.4),
                ]
            })
    }
}

/// 重なった面の 1 層。`id` はホストが決める識別子で、スタック内で一意にする。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OverlayLayer {
    pub id: u32,
    /// `OutsidePress` で閉じない。`Escape` では閉じる。
    pub modal: bool,
}

/// 開いている面の重なり。層は背面から前面の順に並び、後に開いた層が前面になる。
///
/// 閉じる規則:
/// - `Escape`: 最前面の 1 層を閉じる (`modal` でも閉じる)。
/// - `OutsidePress { inside }`: `inside` はポインタの下にある最前面の層 (どの層にもなければ `None`)。
///   `inside` より前面の層を、前面から順に閉じる。`modal` の層に達したら止める。
///   `None` のときは、どの層も閉じ元にならないため、`modal` の層に達するまで全ての層を閉じる。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct OverlayStackState {
    layers: Vec<OverlayLayer>,
}

impl OverlayStackState {
    #[must_use]
    pub const fn new() -> Self {
        Self { layers: Vec::new() }
    }

    #[must_use]
    pub fn with_layer(mut self, layer: OverlayLayer) -> Self {
        self.layers.retain(|open| open.id != layer.id);
        self.layers.push(layer);
        self
    }

    #[must_use]
    pub fn with_layers(mut self, layers: impl IntoIterator<Item = OverlayLayer>) -> Self {
        self.layers.clear();
        for layer in layers {
            self = self.with_layer(layer);
        }
        self
    }

    /// 背面から前面の順の層。
    #[must_use]
    pub fn layers(&self) -> &[OverlayLayer] {
        &self.layers
    }

    #[must_use]
    pub fn contains(&self, id: u32) -> bool {
        self.layers.iter().any(|layer| layer.id == id)
    }

    #[must_use]
    pub fn frontmost(&self) -> Option<OverlayLayer> {
        self.layers.last().copied()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OverlayStackAction {
    /// `layer` を最前面へ置く。同じ `id` の層があれば置き換える。
    Open(OverlayLayer),
    Close(u32),
    Escape,
    OutsidePress {
        inside: Option<u32>,
    },
}

#[derive(Debug, Default, Clone, Copy)]
pub struct OverlayStack;

impl Reducer for OverlayStack {
    type State = OverlayStackState;
    type Action = OverlayStackAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            OverlayStackAction::Open(layer) => {
                state.layers.retain(|open| open.id != layer.id);
                state.layers.push(layer);
            }
            OverlayStackAction::Close(id) => state.layers.retain(|layer| layer.id != id),
            OverlayStackAction::Escape => {
                state.layers.pop();
            }
            OverlayStackAction::OutsidePress { inside } => {
                while let Some(front) = state.frontmost() {
                    if Some(front.id) == inside || front.modal {
                        break;
                    }
                    state.layers.pop();
                }
            }
        }
        Effect::none()
    }
}
