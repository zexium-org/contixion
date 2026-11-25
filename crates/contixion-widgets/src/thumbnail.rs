//! `Thumbnail` ウィジェット (SDD 準拠)。小さな見本の面。
//!
//! 一辺は `thumbnail-size-{100,300,500,700}` のうち最も近い段へ割り当てる (`N50`..`N100` は 100、`N200`, `N300` は 300、
//! `N400`, `N500` は 500、`N600` 以上は 700)。`new` の段は `N300`。`hide_image` は画像の描画 (Q4) がないため未対応。角丸は
//! `thumbnail-corner-radius`、縁は `thumbnail-border-color` を `thumbnail-border-opacity` で薄めた 1 px
//! (太さは tokens にない (D7))、無効時は全体へ `thumbnail-opacity-disabled` を掛ける。
//! 画像の描画 (Q4) がないため、中身は単色の `fill` で代える。透過の市松模様は描かない。

use crate::tokens::{Scale, Theme};
use accesskit::{Node, Role};
use contixion_core::{Effect, Reducer};
use contixion_design_data::components::{ThumbnailOptions, ThumbnailSize};

use crate::common::{Size, token_length};
use crate::view::{self, View};

const BORDER_WIDTH: f32 = 1.0;

#[derive(Debug, Clone, PartialEq)]
pub struct ThumbnailState {
    pub label: String,
    pub fill: [f32; 4],
    pub options: ThumbnailOptions,
}

impl ThumbnailState {
    #[must_use]
    pub fn new(label: impl Into<String>, fill: [f32; 4]) -> Self {
        Self {
            label: label.into(),
            fill,
            options: ThumbnailOptions {
                size: ThumbnailSize::N300,
                ..ThumbnailOptions::default()
            },
        }
    }

    #[must_use]
    pub const fn with_size(mut self, size: Size) -> Self {
        self.options.size = match size {
            Size::S => ThumbnailSize::N100,
            Size::M => ThumbnailSize::N300,
            Size::L => ThumbnailSize::N500,
            Size::XL => ThumbnailSize::N700,
        };
        self
    }

    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.options.is_disabled = disabled;
        self
    }

    #[must_use]
    pub const fn is_disabled(&self) -> bool {
        self.options.is_disabled
    }

    /// 一辺。
    #[must_use]
    pub fn side(&self, scale: Scale) -> f32 {
        let (name, fallback) = match self.options.size {
            ThumbnailSize::N50 | ThumbnailSize::N75 | ThumbnailSize::N100 => {
                ("thumbnail-size-100", 24.0)
            }
            ThumbnailSize::N200 | ThumbnailSize::N300 => ("thumbnail-size-300", 32.0),
            ThumbnailSize::N400 | ThumbnailSize::N500 => ("thumbnail-size-500", 40.0),
            ThumbnailSize::N600
            | ThumbnailSize::N700
            | ThumbnailSize::N800
            | ThumbnailSize::N900
            | ThumbnailSize::N1000 => ("thumbnail-size-700", 48.0),
        };
        token_length(name, scale, fallback)
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::Image
    }

    #[must_use]
    pub fn node(&self) -> Node {
        let mut node = Node::new(Role::Image);
        node.set_label(self.label.as_str());
        if self.options.is_disabled {
            node.set_disabled();
        }
        node
    }

    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let side = self.side(scale);
        let radius = token_length("thumbnail-corner-radius", scale, 3.0);
        let fade = if self.options.is_disabled {
            token_length("thumbnail-opacity-disabled", scale, 0.3)
        } else {
            1.0
        };
        let edge = view::token_color("thumbnail-border-color", theme, scale);
        let edge = [
            edge[0],
            edge[1],
            edge[2],
            token_length("thumbnail-border-opacity", scale, 0.1) * fade,
        ];
        let fill = [
            self.fill[0],
            self.fill[1],
            self.fill[2],
            self.fill[3] * fade,
        ];
        View::boxed()
            .size(side, side)
            .radius(radius)
            .border(BORDER_WIDTH, edge)
            .with(
                View::boxed()
                    .size(
                        2.0f32.mul_add(-BORDER_WIDTH, side),
                        2.0f32.mul_add(-BORDER_WIDTH, side),
                    )
                    .radius(radius)
                    .fill(fill),
            )
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ThumbnailAction {
    SetDisabled(bool),
    SetFill([f32; 4]),
}

#[derive(Debug, Default, Clone, Copy)]
pub struct Thumbnail;

impl Reducer for Thumbnail {
    type State = ThumbnailState;
    type Action = ThumbnailAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            ThumbnailAction::SetDisabled(disabled) => state.options.is_disabled = disabled,
            ThumbnailAction::SetFill(fill) => state.fill = fill,
        }
        Effect::none()
    }
}
