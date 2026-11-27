//! `Underlay` と `Modal` (SWC)。画面根へ置く半透明の覆いと、その上の内容。
//!
//! `Underlay` は `overlay-color` を `overlay-opacity` の不透明度で画面全体へ塗る。
//! `Modal` は覆いの上へ内容を置く。配置は `ModalKind` が決め、`content_rect` が純関数として返す。

use crate::tokens::{Scale, Theme, token_by_name};
use accesskit::Role;
use contixion_core::{Effect, Reducer};

use crate::common::resolve_length_or;
use crate::view::{self, View};

/// `Fullscreen` の四辺に残す余白。SWC の CSS の値で、tokens にない (D7)。
const FULLSCREEN_MARGIN: f32 = 20.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct UnderlayState {
    open: bool,
}

impl UnderlayState {
    #[must_use]
    pub const fn new() -> Self {
        Self { open: false }
    }

    #[must_use]
    pub const fn with_open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    #[must_use]
    pub const fn is_open(&self) -> bool {
        self.open
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::GenericContainer
    }

    /// 覆いの色。`overlay-color` に `overlay-opacity` を掛ける。
    #[must_use]
    pub fn color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        let base = view::token_color("overlay-color", theme, scale);
        [
            base[0],
            base[1],
            base[2],
            resolve_length_or(token_by_name("overlay-opacity"), theme, scale, 0.4),
        ]
    }

    /// `viewport` ([幅, 高さ]) を覆う箱。閉じていれば空。
    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale, viewport: [f32; 2]) -> View {
        if !self.open {
            return View::empty();
        }
        View::boxed()
            .size(viewport[0], viewport[1])
            .fill(self.color(theme, scale))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnderlayAction {
    Open,
    Close,
}

#[derive(Debug, Default, Clone, Copy)]
pub struct Underlay;

impl Reducer for Underlay {
    type State = UnderlayState;
    type Action = UnderlayAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        state.open = matches!(action, UnderlayAction::Open);
        Effect::none()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ModalKind {
    /// 内容の寸法で中央へ置く。
    #[default]
    Default,
    /// 四辺に `FULLSCREEN_MARGIN` を残して画面を満たす。
    Fullscreen,
    /// 余白なしで画面を満たす。
    FullscreenTakeover,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ModalState {
    pub kind: ModalKind,
    open: bool,
}

impl ModalState {
    #[must_use]
    pub const fn new(kind: ModalKind) -> Self {
        Self { kind, open: false }
    }

    #[must_use]
    pub const fn with_open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    #[must_use]
    pub const fn is_open(&self) -> bool {
        self.open
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::Dialog
    }

    /// 内容の矩形 `[x, y, 幅, 高さ]`。`Default` は `content` ([幅, 高さ]) を中央へ置く。
    /// 画面より大きい内容は左上へ寄せる。
    #[must_use]
    pub fn content_rect(&self, viewport: [f32; 2], content: [f32; 2]) -> [f32; 4] {
        match self.kind {
            ModalKind::Default => [
                ((viewport[0] - content[0]) / 2.0).max(0.0),
                ((viewport[1] - content[1]) / 2.0).max(0.0),
                content[0],
                content[1],
            ],
            ModalKind::Fullscreen => [
                FULLSCREEN_MARGIN,
                FULLSCREEN_MARGIN,
                (FULLSCREEN_MARGIN.mul_add(-2.0, viewport[0])).max(0.0),
                (FULLSCREEN_MARGIN.mul_add(-2.0, viewport[1])).max(0.0),
            ],
            ModalKind::FullscreenTakeover => [0.0, 0.0, viewport[0], viewport[1]],
        }
    }

    /// 覆いと内容。内容の `View` は `content` ([幅, 高さ]) の寸法を持つ前提で、
    /// `Fullscreen` と `FullscreenTakeover` では寸法を画面へ合わせる。閉じていれば空。
    #[must_use]
    pub fn view_with(
        &self,
        theme: Theme,
        scale: Scale,
        viewport: [f32; 2],
        content: [f32; 2],
        body: View,
    ) -> View {
        if !self.open {
            return View::empty();
        }
        let [x, y, width, height] = self.content_rect(viewport, content);
        let underlay = UnderlayState::new()
            .with_open(self.kind != ModalKind::FullscreenTakeover)
            .view(theme, scale, viewport);
        View::boxed()
            .size(viewport[0], viewport[1])
            .with(underlay)
            .with(body.size(width, height).at(x, y))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModalAction {
    Open,
    Close,
}

#[derive(Debug, Default, Clone, Copy)]
pub struct Modal;

impl Reducer for Modal {
    type State = ModalState;
    type Action = ModalAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        state.open = matches!(action, ModalAction::Open);
        Effect::none()
    }
}
