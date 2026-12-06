//! `BodyState` ウィジェット (SDD `body` 準拠)。部品内と文章のかたまりに使う本文。
//!
//! 文字の大きさは `font-size-*`、字の太さと色は SDD の `font-weight`・`color`。`script`・`classification` は反映しない。

use std::ops::Deref;

use accesskit::Role;
use contixion_design_data::components::BodyPart;
pub use contixion_design_data::components::{BodyOptions, BodySize};

use crate::common::length_of;
use crate::tokens::{Scale, Theme, TokenName};
use crate::typography::{self, Style, Weight};
use crate::view::{self, View};

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct BodyState {
    options: BodyOptions,
    pub text: String,
}

impl Deref for BodyState {
    type Target = BodyOptions;

    fn deref(&self) -> &Self::Target {
        &self.options
    }
}

impl BodyState {
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            ..Self::default()
        }
    }

    #[must_use]
    pub const fn with_size(mut self, size: BodySize) -> Self {
        self.options.size = size;
        self
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::Paragraph
    }

    /// `font-size-*` の添字。
    const fn font_index(&self) -> u16 {
        match self.options.size {
            BodySize::Xxs => 50,
            BodySize::Xs => 75,
            BodySize::S => 100,
            BodySize::M => 200,
            BodySize::L => 300,
            BodySize::Xl => 400,
            BodySize::Xxl => 500,
            BodySize::Xxxl => 600,
        }
    }

    const WEIGHT: Weight = Weight::Regular;

    #[must_use]
    pub fn font_size(&self, scale: Scale) -> f32 {
        typography::font_size(self.font_index(), scale)
    }

    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let style = Style {
            font_index: self.font_index(),
            weight: Self::WEIGHT,
            color: view::gray(800, theme, scale),
            margin: (0.75, 0.75),
        };
        let height = self.font_size(scale) * length_of(TokenName::LineHeight200, scale);
        typography::run(&self.text, &style, scale)
            .height(height)
            .target(BodyPart::Text as u32)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn draws_one_text_node() {
        let view = BodyState::new("text").view(Theme::Light, Scale::Desktop);
        assert_eq!(view.node_count(), 1);
    }

    #[test]
    fn larger_step_gives_larger_font() {
        let small = BodyState::new("t").with_size(BodySize::Xxs);
        let large = BodyState::new("t").with_size(BodySize::Xxxl);
        assert!(large.font_size(Scale::Desktop) > small.font_size(Scale::Desktop));
    }
}
