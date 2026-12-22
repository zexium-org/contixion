//! `TitleState` ウィジェット (SDD `title` 準拠)。大きく目立つ見出しと表示文字。
//!
//! 文字の大きさは `font-size-*`、色は `title-color`。
//! 字の太さと斜体は `emphasis`・`family`・`script` から `title-*-font-weight`・`title-*-font-style` の表で決める。
//! 斜体は `TextRun` が持たないため `is_italic` で返し、ノードには付けない。字体 (`family`) も同様に反映しない。
//! `script` が `cjk` のときは一段小さい文字 (`title-cjk-size-*`) で、斜体にはならない。
//! 既定の太さは `bold` のままだが、`emphasized`・`strong` は `extra-bold` になる。
//! 行の高さ (`cjk-line-height-100`) は `line_height` で返すが、ノードの高さには付けない。

use std::ops::Deref;

use accesskit::Role;
use contixion_design_data::components::TitlePart;
pub use contixion_design_data::components::{TitleOptions, TitleScript, TitleSize};

use crate::tokens::{Scale, Theme};
use crate::typography::{self, Script, Style, Weight};
use crate::view::{self, View};

/// SDD の option `family`。生成型の `family` は使わず、ここで定義する (`detail` と同じ扱い)。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TitleFamily {
    #[default]
    SansSerif,
    Serif,
}

/// SDD の option `emphasis` (集合)。生成型は配列の option を持たないため、ここで定義する。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TitleEmphasis {
    pub emphasized: bool,
    pub strong: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TitleState {
    options: TitleOptions,
    emphasis: TitleEmphasis,
    family: TitleFamily,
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

    #[must_use]
    pub const fn with_emphasis(mut self, emphasis: TitleEmphasis) -> Self {
        self.emphasis = emphasis;
        self
    }

    #[must_use]
    pub const fn with_family(mut self, family: TitleFamily) -> Self {
        self.family = family;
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

    /// `title-{family,cjk}-{emphasis}-font-weight` の表。
    const fn weight(&self) -> Weight {
        match self.script() {
            Script::Cjk if self.emphasis.emphasized || self.emphasis.strong => Weight::ExtraBold,
            Script::Latin if self.emphasis.strong => match self.family {
                TitleFamily::SansSerif => Weight::ExtraBold,
                TitleFamily::Serif => Weight::Black,
            },
            _ => Weight::Bold,
        }
    }

    /// 斜体か (`font-style: italic`)。`latin` の `emphasized` だけが斜体で、`cjk` は太さで表す。
    #[must_use]
    pub const fn is_italic(&self) -> bool {
        self.emphasis.emphasized && matches!(self.script(), Script::Latin)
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
    fn emphasis_and_family_follow_the_font_table() {
        let emphasized = TitleEmphasis {
            emphasized: true,
            strong: false,
        };
        let strong = TitleEmphasis {
            emphasized: false,
            strong: true,
        };
        let sans = TitleState::new("t");
        assert_eq!(sans.weight(), Weight::Bold);
        assert!(!sans.is_italic());
        let latin = sans.clone().with_emphasis(emphasized);
        assert_eq!(latin.weight(), Weight::Bold);
        assert!(latin.is_italic());
        assert_eq!(
            sans.clone().with_emphasis(strong).weight(),
            Weight::ExtraBold
        );
        assert_eq!(
            sans.clone()
                .with_family(TitleFamily::Serif)
                .with_emphasis(strong)
                .weight(),
            Weight::Black
        );
        // `cjk` は斜体にならず、`emphasized`・`strong` とも `extra-bold`。
        for emphasis in [emphasized, strong] {
            let cjk = sans
                .clone()
                .with_script(TitleScript::Cjk)
                .with_emphasis(emphasis);
            assert_eq!(cjk.weight(), Weight::ExtraBold);
            assert!(!cjk.is_italic());
        }
        let view = sans
            .with_emphasis(strong)
            .view(Theme::Light, Scale::Desktop);
        assert_eq!(view.text.map(|run| run.weight), Some(800.0));
    }

    #[test]
    fn larger_step_gives_larger_font() {
        let small = TitleState::new("t").with_size(TitleSize::Xs);
        let large = TitleState::new("t").with_size(TitleSize::Xxxl);
        assert!(large.font_size(Scale::Desktop) > small.font_size(Scale::Desktop));
    }
}
