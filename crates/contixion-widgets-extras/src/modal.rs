//! `Underlay` and `Modal` (SWC): a translucent overlay and content on top of it.

use crate::tokens::{Scale, Theme, token_by_name};
use accesskit::Role;
use contixion_core::{Effect, Reducer};

use crate::common::resolve_length_or;
use crate::view::{self, View};

/// Not in the tokens (D7); taken from SWC CSS.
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
    #[default]
    Default,
    Fullscreen,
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

    /// `Default` centers `content`; content larger than the screen is pinned top-left.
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
