//! `CodeState` ウィジェット (SDD `code` 準拠)。行内とブロックのコード。SDD は等幅 (Source Code Pro) だが、`TextRun` が字体を持たないため反映しない。
//!
//! 文字の大きさは `font-size-*`、字の太さと色は SDD の `font-weight`・`color`。`script`・`classification` は反映しない。

use std::ops::Deref;

use accesskit::Role;
use contixion_design_data::components::CodePart;
pub use contixion_design_data::components::{CodeOptions, CodeSize};

use crate::common::length_of;
use crate::tokens::{Scale, Theme, TokenName};
use crate::typography::{self, Style, Weight};
use crate::view::{self, View};

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CodeState {
    options: CodeOptions,
    pub text: String,
}

impl Deref for CodeState {
    type Target = CodeOptions;

    fn deref(&self) -> &Self::Target {
        &self.options
    }
}

impl CodeState {
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            ..Self::default()
        }
    }

    #[must_use]
    pub const fn with_size(mut self, size: CodeSize) -> Self {
        self.options.size = size;
        self
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::Code
    }

    /// `font-size-*` の添字。
    const fn font_index(&self) -> u16 {
        match self.options.size {
            CodeSize::Xs => 75,
            CodeSize::S => 100,
            CodeSize::M => 200,
            CodeSize::L => 300,
            CodeSize::Xl => 400,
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
            margin: (0.0, 0.0),
        };
        let height = self.font_size(scale) * length_of(TokenName::LineHeight200, scale);
        typography::run(&self.text, &style, scale)
            .height(height)
            .target(CodePart::Text as u32)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn draws_one_text_node() {
        let view = CodeState::new("text").view(Theme::Light, Scale::Desktop);
        assert_eq!(view.node_count(), 1);
    }

    #[test]
    fn larger_step_gives_larger_font() {
        let small = CodeState::new("t").with_size(CodeSize::Xs);
        let large = CodeState::new("t").with_size(CodeSize::Xl);
        assert!(large.font_size(Scale::Desktop) > small.font_size(Scale::Desktop));
    }
}
