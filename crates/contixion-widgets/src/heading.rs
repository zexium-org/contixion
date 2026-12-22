//! `HeadingState` ウィジェット (SDD `heading` 準拠)。階層を作る見出し文字。
//!
//! 文字の大きさは `font-size-*`、字の太さと色は SDD の `font-weight`・`color`。`classification` は反映しない。
//! `script` が `cjk` のときは一段小さい文字 (`heading-cjk-size-*`、`xxs` は同じ) で、
//! 太さは `weight` によらず `extra-bold` (`heading-cjk-font-weight`、`heavy` でも同じ)。
//! 行の高さ (`cjk-line-height-100`) は `line_height` で返すが、ノードの高さには付けない。

use std::ops::Deref;

use accesskit::Role;
use contixion_design_data::components::HeadingPart;
pub use contixion_design_data::components::{
    HeadingOptions, HeadingScript, HeadingSize, HeadingWeight,
};

use crate::tokens::{Scale, Theme};
use crate::typography::{self, Script, Style, Weight};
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
    pub const fn with_script(mut self, script: HeadingScript) -> Self {
        self.options.script = script;
        self
    }

    const fn script(&self) -> Script {
        match self.options.script {
            HeadingScript::Latin => Script::Latin,
            HeadingScript::Cjk => Script::Cjk,
        }
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::Heading
    }

    /// `font-size-*` の添字。`cjk` は一段小さい (`heading-cjk-size-*`) が、`xxs` は同じ。
    const fn font_index(&self) -> u16 {
        match (self.options.size, self.script()) {
            (HeadingSize::Xxs, _) => 100,
            (HeadingSize::Xs, Script::Latin) => 300,
            (HeadingSize::Xs, Script::Cjk) => 200,
            (HeadingSize::S, Script::Latin) => 400,
            (HeadingSize::S, Script::Cjk) => 300,
            (HeadingSize::M, Script::Latin) => 500,
            (HeadingSize::M, Script::Cjk) => 400,
            (HeadingSize::L, Script::Latin) => 700,
            (HeadingSize::L, Script::Cjk) => 600,
            (HeadingSize::Xl, Script::Latin) => 900,
            (HeadingSize::Xl, Script::Cjk) => 800,
            (HeadingSize::Xxl, Script::Latin) => 1100,
            (HeadingSize::Xxl, Script::Cjk) => 1000,
            (HeadingSize::Xxxl, Script::Latin) => 1300,
            (HeadingSize::Xxxl, Script::Cjk) => 1200,
            (HeadingSize::Xxxxl, Script::Latin) => 1500,
            (HeadingSize::Xxxxl, Script::Cjk) => 1400,
        }
    }

    /// `heavy` は `black`、既定は `extra-bold` (`sans-serif`)。
    /// `cjk` は `weight` によらず `extra-bold`。
    const fn weight(&self) -> Weight {
        match (self.script(), self.options.weight) {
            (Script::Cjk, _) | (Script::Latin, HeadingWeight::Default) => Weight::ExtraBold,
            (Script::Latin, HeadingWeight::Heavy) => Weight::Black,
        }
    }

    #[must_use]
    pub fn font_size(&self, scale: Scale) -> f32 {
        typography::font_size(self.font_index(), scale)
    }

    /// 行の高さの倍率。`latin` は `line-height-100`、`cjk` は `cjk-line-height-100`。
    #[must_use]
    pub fn line_height(&self, scale: Scale) -> f32 {
        typography::line_height(self.script(), 100, scale)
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
    fn cjk_is_smaller_with_wider_line_height() {
        let latin = HeadingState::new("t");
        let cjk = latin.clone().with_script(HeadingScript::Cjk);
        assert_eq!(cjk.options.script, HeadingScript::Cjk);
        assert!(cjk.font_size(Scale::Desktop) < latin.font_size(Scale::Desktop));
        assert!(cjk.line_height(Scale::Desktop) > latin.line_height(Scale::Desktop));
        // `xxs` は cjk でも同じ大きさ。
        let small = HeadingState::new("t").with_size(HeadingSize::Xxs);
        let small_cjk = small.clone().with_script(HeadingScript::Cjk);
        assert!(
            (small_cjk.font_size(Scale::Desktop) - small.font_size(Scale::Desktop)).abs() < 0.01
        );
    }

    #[test]
    fn cjk_heavy_is_not_black() {
        let heavy = HeadingState::new("t")
            .with_weight(HeadingWeight::Heavy)
            .with_script(HeadingScript::Cjk);
        assert_eq!(heavy.weight(), Weight::ExtraBold);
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
