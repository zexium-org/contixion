//! `TitleState` ウィジェット (SDD `title` 準拠)。大きく目立つ見出しと表示文字。
//!
//! 文字の大きさは `font-size-*`、字の太さと色は SDD の `font-weight`・`color`。`classification` は反映しない。
//! `script` が `cjk` のときは一段小さい文字 (`title-cjk-size-*`)。太さは `bold` のまま。
//! 行の高さ (`cjk-line-height-100`) は `line_height` で返すが、ノードの高さには付けない。

use std::ops::Deref;

use accesskit::Role;
use contixion_design_data::components::TitlePart;
pub use contixion_design_data::components::{TitleOptions, TitleScript, TitleSize};

use crate::tokens::{Scale, Theme};
use crate::typography::{self, Script, Style, Weight};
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
    pub const fn with_script(mut self, script: TitleScript) -> Self {
        self.options.script = script;
        self
    }

    const fn script(&self) -> Script {
        match self.options.script {
            TitleScript::Latin => Script::Latin,
            TitleScript::Cjk => Script::Cjk,
        }
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::Heading
    }

    /// `font-size-*` の添字。`cjk` は一段小さい (`title-cjk-size-*`)。
    const fn font_index(&self) -> u16 {
        match (self.options.size, self.script()) {
            (TitleSize::Xs, Script::Latin) => 75,
            (TitleSize::Xs, Script::Cjk) => 50,
            (TitleSize::S, Script::Latin) => 100,
            (TitleSize::S, Script::Cjk) => 75,
            (TitleSize::M, Script::Latin) => 200,
            (TitleSize::M, Script::Cjk) => 100,
            (TitleSize::L, Script::Latin) => 300,
            (TitleSize::L, Script::Cjk) => 200,
            (TitleSize::Xl, Script::Latin) => 400,
            (TitleSize::Xl, Script::Cjk) => 300,
            (TitleSize::Xxl, Script::Latin) => 500,
            (TitleSize::Xxl, Script::Cjk) => 400,
            (TitleSize::Xxxl, Script::Latin) => 600,
            (TitleSize::Xxxl, Script::Cjk) => 500,
        }
    }

    const WEIGHT: Weight = Weight::Bold;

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
    fn cjk_is_smaller_with_wider_line_height() {
        let latin = TitleState::new("t");
        let cjk = latin.clone().with_script(TitleScript::Cjk);
        assert_eq!(cjk.options.script, TitleScript::Cjk);
        assert!(cjk.font_size(Scale::Desktop) < latin.font_size(Scale::Desktop));
        assert!(cjk.line_height(Scale::Desktop) > latin.line_height(Scale::Desktop));
    }

    #[test]
    fn larger_step_gives_larger_font() {
        let small = TitleState::new("t").with_size(TitleSize::Xs);
        let large = TitleState::new("t").with_size(TitleSize::Xxxl);
        assert!(large.font_size(Scale::Desktop) > small.font_size(Scale::Desktop));
    }
}
