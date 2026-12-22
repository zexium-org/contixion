//! `BodyState` ウィジェット (SDD `body` 準拠)。部品内と文章のかたまりに使う本文。
//!
//! 文字の大きさは `font-size-*`、字の太さと色は SDD の `font-weight`・`color`。`classification` は反映しない。
//! `script` が `cjk` のときは一段小さい文字 (`body-cjk-size-*`) と広い行の高さ (`cjk-line-height-200`)。太さは `regular` のまま。

use std::ops::Deref;

use accesskit::Role;
use contixion_design_data::components::BodyPart;
pub use contixion_design_data::components::{BodyOptions, BodyScript, BodySize};

use crate::tokens::{Scale, Theme};
use crate::typography::{self, Script, Style, Weight};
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
    pub const fn with_script(mut self, script: BodyScript) -> Self {
        self.options.script = script;
        self
    }

    const fn script(&self) -> Script {
        match self.options.script {
            BodyScript::Latin => Script::Latin,
            BodyScript::Cjk => Script::Cjk,
        }
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::Paragraph
    }

    /// `font-size-*` の添字。`cjk` は一段小さい (`body-cjk-size-*`)。
    const fn font_index(&self) -> u16 {
        match (self.options.size, self.script()) {
            (BodySize::Xxs, Script::Latin) => 50,
            (BodySize::Xxs, Script::Cjk) => 25,
            (BodySize::Xs, Script::Latin) => 75,
            (BodySize::Xs, Script::Cjk) => 50,
            (BodySize::S, Script::Latin) => 100,
            (BodySize::S, Script::Cjk) => 75,
            (BodySize::M, Script::Latin) => 200,
            (BodySize::M, Script::Cjk) => 100,
            (BodySize::L, Script::Latin) => 300,
            (BodySize::L, Script::Cjk) => 200,
            (BodySize::Xl, Script::Latin) => 400,
            (BodySize::Xl, Script::Cjk) => 300,
            (BodySize::Xxl, Script::Latin) => 500,
            (BodySize::Xxl, Script::Cjk) => 400,
            (BodySize::Xxxl, Script::Latin) => 600,
            (BodySize::Xxxl, Script::Cjk) => 500,
        }
    }

    const WEIGHT: Weight = Weight::Regular;

    #[must_use]
    pub fn font_size(&self, scale: Scale) -> f32 {
        typography::font_size(self.font_index(), scale)
    }

    /// 行の高さの倍率。`latin` は `line-height-200`、`cjk` は `cjk-line-height-200`。
    #[must_use]
    pub fn line_height(&self, scale: Scale) -> f32 {
        typography::line_height(self.script(), 200, scale)
    }

    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let style = Style {
            font_index: self.font_index(),
            weight: Self::WEIGHT,
            color: view::gray(800, theme, scale),
            margin: (0.75, 0.75),
        };
        let height = self.font_size(scale) * self.line_height(scale);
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
    fn cjk_is_smaller_with_wider_line_height() {
        let latin = BodyState::new("t");
        let cjk = latin.clone().with_script(BodyScript::Cjk);
        assert_eq!(cjk.options.script, BodyScript::Cjk);
        assert!(cjk.font_size(Scale::Desktop) < latin.font_size(Scale::Desktop));
        assert!(cjk.line_height(Scale::Desktop) > latin.line_height(Scale::Desktop));
    }

    #[test]
    fn larger_step_gives_larger_font() {
        let small = BodyState::new("t").with_size(BodySize::Xxs);
        let large = BodyState::new("t").with_size(BodySize::Xxxl);
        assert!(large.font_size(Scale::Desktop) > small.font_size(Scale::Desktop));
    }
}
