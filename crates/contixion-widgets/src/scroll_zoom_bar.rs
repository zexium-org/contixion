//! `ScrollZoomBarState` (SDD `scroll-zoom-bar` 準拠)。表示範囲 (`extent`) と位置 (`position`) を示す横棒。
//!
//! 軌道の長さに対する割合で、つまみの長さと位置を決める。いずれも `0.0..=1.0`。

use accesskit::Role;

use crate::tokens::{Scale, Theme};
use crate::view::{self, View};

const THICKNESS: f32 = 8.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScrollZoomBarState {
    extent: f32,
    position: f32,
}

impl Default for ScrollZoomBarState {
    fn default() -> Self {
        Self {
            extent: 1.0,
            position: 0.0,
        }
    }
}

impl ScrollZoomBarState {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// 表示範囲を変える。位置は、つまみが軌道に収まるよう丸める。
    pub const fn set_extent(&mut self, extent: f32) {
        self.extent = extent.clamp(0.0, 1.0);
        self.position = self.position.min(1.0 - self.extent);
    }

    pub const fn set_position(&mut self, position: f32) {
        self.position = position.clamp(0.0, 1.0 - self.extent);
    }

    #[must_use]
    pub const fn extent(&self) -> f32 {
        self.extent
    }

    #[must_use]
    pub const fn position(&self) -> f32 {
        self.position
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::ScrollBar
    }

    #[must_use]
    pub fn view(&self, length: f32, theme: Theme, scale: Scale) -> View {
        View::row()
            .size(length, THICKNESS)
            .radius(THICKNESS / 2.0)
            .fill(view::gray(300, theme, scale))
            .with(
                View::boxed()
                    .size(length * self.extent, THICKNESS)
                    .radius(THICKNESS / 2.0)
                    .margin(length * self.position, 0.0, 0.0, 0.0)
                    .fill(view::gray(700, theme, scale)),
            )
    }
}
