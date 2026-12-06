//! `TitleState` ウィジェット (SDD `title` 準拠)。大きく目立つ見出しと表示文字。
//!
//! 文字の大きさは `font-size-*`、字の太さと色は SDD の `font-weight`・`color`。`script`・`classification` は反映しない。

use std::ops::Deref;

use accesskit::Role;
use contixion_design_data::components::TitlePart;
pub use contixion_design_data::components::{TitleOptions, TitleSize};

use crate::tokens::{Scale, Theme};
use crate::typography::{self, Style, Weight};
use crate::view::{self, View};

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TitleState {
    options: TitleOptions,
    pub text: String,
}

impl Deref for TitleState {
    type Target = TitleOptions;

    fn deref(&self) -> &Self::Target {
        &self.options
    }
}

impl TitleState {
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            ..Self::default()
        }
    }

    #[must_use]
    pub const fn with_size(mut self, size: TitleSize) -> Self {
        self.options.size = size;
        self
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::Heading
    }

    /// `font-size-*` の添字。
    const fn font_index(&self) -> u16 {
        match self.options.size {
            TitleSize::Xs => 75,
            TitleSize::S => 100,
            TitleSize::M => 200,
            TitleSize::L => 300,
            TitleSize::Xl => 400,
            TitleSize::Xxl => 500,
            TitleSize::Xxxl => 600,
        }
    }

    const WEIGHT: Weight = Weight::Bold;

    #[must_use]
    pub fn font_size(&self, scale: Scale) -> f32 {
        typography::font_size(self.font_index(), scale)
    }

    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let style = Style {
            font_index: self.font_index(),
            weight: Self::WEIGHT,
            color: view::token_color("title-color", theme, scale),
            margin: (0.888_888_9, 0.25),
        };
        typography::run(&self.text, &style, scale).target(TitlePart::Text as u32)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn draws_one_text_node() {
        let view = TitleState::new("text").view(Theme::Light, Scale::Desktop);
        assert_eq!(view.node_count(), 1);
    }

    #[test]
    fn larger_step_gives_larger_font() {
        let small = TitleState::new("t").with_size(TitleSize::Xs);
        let large = TitleState::new("t").with_size(TitleSize::Xxxl);
        assert!(large.font_size(Scale::Desktop) > small.font_size(Scale::Desktop));
    }
}
