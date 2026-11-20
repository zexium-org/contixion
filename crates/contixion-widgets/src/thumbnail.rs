//! `Thumbnail` ウィジェット (SWC)。小さな見本の面。
//!
//! 一辺は `thumbnail-size-{100,300,500,700}` を `Size` の `S`, `M`, `L`, `XL` へ割り当てる。角丸は
//! `thumbnail-corner-radius`、縁は `thumbnail-border-color` を `thumbnail-border-opacity` で薄めた 1 px
//! (太さは tokens にない (D7))、無効時は全体へ `thumbnail-opacity-disabled` を掛ける。
//! 画像の描画 (Q4) がないため、中身は単色の `fill` で代える。透過の市松模様は描かない。

use accesskit::{Node, Role};
use contixion_core::{Effect, Reducer};
use contixion_tokens::{Scale, Theme};

use crate::common::{Size, token_length};
use crate::view::{self, View};

const BORDER_WIDTH: f32 = 1.0;

#[derive(Debug, Clone, PartialEq)]
pub struct ThumbnailState {
    pub label: String,
    pub fill: [f32; 4],
    pub size: Size,
    disabled: bool,
}

impl ThumbnailState {
    #[must_use]
    pub fn new(label: impl Into<String>, fill: [f32; 4]) -> Self {
        Self {
            label: label.into(),
            fill,
            size: Size::M,
            disabled: false,
        }
    }

    #[must_use]
    pub const fn with_size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    #[must_use]
    pub const fn is_disabled(&self) -> bool {
        self.disabled
    }

    /// 一辺。
    #[must_use]
    pub fn side(&self, scale: Scale) -> f32 {
        let (name, fallback) = match self.size {
            Size::S => ("thumbnail-size-100", 24.0),
            Size::M => ("thumbnail-size-300", 32.0),
            Size::L => ("thumbnail-size-500", 40.0),
            Size::XL => ("thumbnail-size-700", 48.0),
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
        if self.disabled {
            node.set_disabled();
        }
        node
    }

    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let side = self.side(scale);
        let radius = token_length("thumbnail-corner-radius", scale, 3.0);
        let fade = if self.disabled {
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
            ThumbnailAction::SetDisabled(disabled) => state.disabled = disabled,
            ThumbnailAction::SetFill(fill) => state.fill = fill,
        }
        Effect::none()
    }
}
