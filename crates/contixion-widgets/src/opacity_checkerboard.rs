//! `OpacityCheckerboardState` (SDD `opacity-checkerboard` 準拠)。透明度の下地の市松。
//!
//! 白地に灰色 (明 225、暗テーマ 219) の升を互い違いに置く。升の辺は小 4・大 8 (モバイル 5・10)。

use accesskit::Role;

use crate::tokens::{Scale, Theme};
use crate::view::View;

const WHITE: [f32; 4] = [1.0; 4];

/// 升の大きさ。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CheckerSize {
    Small,
    #[default]
    Large,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OpacityCheckerboardState {
    size: CheckerSize,
    columns: u16,
    rows: u16,
}

impl OpacityCheckerboardState {
    #[must_use]
    pub const fn new(size: CheckerSize, columns: u16, rows: u16) -> Self {
        Self {
            size,
            columns,
            rows,
        }
    }

    #[must_use]
    pub const fn square(&self, scale: Scale) -> f32 {
        match (self.size, scale) {
            (CheckerSize::Small, Scale::Desktop) => 4.0,
            (CheckerSize::Large, Scale::Desktop) => 8.0,
            (CheckerSize::Small, Scale::Mobile) => 5.0,
            (CheckerSize::Large, Scale::Mobile) => 10.0,
        }
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::Image
    }

    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let side = self.square(scale);
        let gray = match theme {
            Theme::Light => 225.0 / 255.0,
            Theme::Dark => 219.0 / 255.0,
        };
        let tile = [gray, gray, gray, 1.0];
        View::clip()
            .size(f32::from(self.columns) * side, f32::from(self.rows) * side)
            .with(View::column().with_all((0..self.rows).map(|row| {
                View::row().with_all((0..self.columns).map(move |column| {
                    View::boxed()
                        .size(side, side)
                        .fill(if (row + column) % 2 == 0 { WHITE } else { tile })
                }))
            })))
    }
}
