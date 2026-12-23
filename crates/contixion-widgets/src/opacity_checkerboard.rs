//! `OpacityCheckerboardState` (SDD `opacity-checkerboard` 準拠)。透明度の下地の市松。
//!
//! `opacity-checkerboard-square-light` と `-square-dark` の升を互い違いに置く。
//! 升の辺は `-square-size-small` (小) と `-square-size-medium` (大)。

use accesskit::Role;

use crate::common::{color_of, length_of};
use crate::tokens::{Scale, Theme, TokenName};
use crate::view::View;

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
    pub const fn with_size(mut self, size: CheckerSize) -> Self {
        self.size = size;
        self
    }

    #[must_use]
    pub const fn with_columns(mut self, columns: u16) -> Self {
        self.columns = columns;
        self
    }

    #[must_use]
    pub const fn with_rows(mut self, rows: u16) -> Self {
        self.rows = rows;
        self
    }

    #[must_use]
    pub fn square(&self, scale: Scale) -> f32 {
        let token = match self.size {
            CheckerSize::Small => TokenName::OpacityCheckerboardSquareSizeSmall,
            CheckerSize::Large => TokenName::OpacityCheckerboardSquareSizeMedium,
        };
        length_of(token, scale)
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::Image
    }

    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let side = self.square(scale);
        let light = color_of(TokenName::OpacityCheckerboardSquareLight, theme, scale);
        let dark = color_of(TokenName::OpacityCheckerboardSquareDark, theme, scale);
        View::clip()
            .size(f32::from(self.columns) * side, f32::from(self.rows) * side)
            .with(View::column().with_all((0..self.rows).map(|row| {
                View::row().with_all((0..self.columns).map(move |column| {
                    View::boxed()
                        .size(side, side)
                        .fill(if (row + column) % 2 == 0 { light } else { dark })
                }))
            })))
    }
}
