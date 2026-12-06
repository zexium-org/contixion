//! `HeadingState` ウィジェット (SDD `heading` 準拠)。階層を作る見出し文字。
//!
//! 文字の大きさは `font-size-*`、字の太さと色は SDD の `font-weight`・`color`。`script`・`classification` は反映しない。

use std::ops::Deref;

use accesskit::Role;
use contixion_design_data::components::HeadingPart;
pub use contixion_design_data::components::{HeadingOptions, HeadingSize, HeadingWeight};

use crate::tokens::{Scale, Theme};
use crate::typography::{self, Style, Weight};
use crate::view::{self, View};

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct HeadingState {
    options: HeadingOptions,
    pub text: String,
}

impl Deref for HeadingState {
    type Target = HeadingOptions;

    fn deref(&self) -> &Self::Target {
        &self.options
    }
}

impl HeadingState {
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            ..Self::default()
        }
    }

    #[must_use]
    pub const fn with_size(mut self, size: HeadingSize) -> Self {
        self.options.size = size;
        self
    }

    #[must_use]
    pub const fn with_weight(mut self, weight: HeadingWeight) -> Self {
        self.options.weight = weight;
        self
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::Heading
    }

    /// `font-size-*` の添字。
    const fn font_index(&self) -> u16 {
        match self.options.size {
            HeadingSize::Xxs => 100,
            HeadingSize::Xs => 300,
            HeadingSize::S => 400,
            HeadingSize::M => 500,
            HeadingSize::L => 700,
            HeadingSize::Xl => 900,
            HeadingSize::Xxl => 1100,
            HeadingSize::Xxxl => 1300,
            HeadingSize::Xxxxl => 1500,
        }
    }

    /// `heavy` は `black`、既定は `extra-bold` (`sans-serif`)。
    const fn weight(&self) -> Weight {
        match self.options.weight {
            HeadingWeight::Default => Weight::ExtraBold,
            HeadingWeight::Heavy => Weight::Black,
        }
    }

    #[must_use]
    pub fn font_size(&self, scale: Scale) -> f32 {
        typography::font_size(self.font_index(), scale)
    }

    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let style = Style {
            font_index: self.font_index(),
            weight: self.weight(),
            color: view::gray(900, theme, scale),
            margin: (0.888_888_9, 0.25),
        };
        typography::run(&self.text, &style, scale).target(HeadingPart::Text as u32)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn draws_one_text_node() {
        let view = HeadingState::new("text").view(Theme::Light, Scale::Desktop);
        assert_eq!(view.node_count(), 1);
    }

    #[test]
    fn larger_step_gives_larger_font() {
        let small = HeadingState::new("t").with_size(HeadingSize::S);
        let large = HeadingState::new("t").with_size(HeadingSize::Xl);
        assert!(large.font_size(Scale::Desktop) > small.font_size(Scale::Desktop));
    }

    #[test]
    fn heavy_is_heavier_than_default() {
        let default = HeadingState::new("t").with_weight(HeadingWeight::Default);
        let heavy = HeadingState::new("t").with_weight(HeadingWeight::Heavy);
        assert!(heavy.weight().value() > default.weight().value());
    }
}
