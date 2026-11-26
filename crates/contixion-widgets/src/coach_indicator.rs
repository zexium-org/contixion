//! `CoachIndicatorState` (SDD `coach-indicator` 準拠)。コーチマークの対象を示す点。
//!
//! 閉じた状態は点、展開した状態は点を半透明の輪で囲む。

use accesskit::Role;

use crate::tokens::{Scale, Theme};
use crate::view::{self, View};

const DOT_DIAMETER: f32 = 8.0;
const RING_DIAMETER: f32 = 24.0;
const RING_ALPHA: f32 = 0.3;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CoachIndicatorState {
    expanded: bool,
}

impl CoachIndicatorState {
    #[must_use]
    pub const fn new() -> Self {
        Self { expanded: false }
    }

    #[must_use]
    pub const fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = expanded;
        self
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::GenericContainer
    }

    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let accent = view::accent_color(theme, scale);
        let dot = view::disc(DOT_DIAMETER, accent);
        if !self.expanded {
            return dot;
        }
        View::row()
            .size(RING_DIAMETER, RING_DIAMETER)
            .radius(RING_DIAMETER / 2.0)
            .fill([accent[0], accent[1], accent[2], RING_ALPHA])
            .align_center()
            .justify_center()
            .with(dot)
    }
}
