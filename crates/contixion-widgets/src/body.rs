//! `BodyState` ウィジェット (SDD `body` 準拠)。部品内と文章のかたまりに使う本文。
//!
//! 文字の大きさは `font-size-*`、色は `gray-800` (`body-color`)。
//! 字の太さと斜体は `emphasis`・`family`・`script` から `body-*-font-weight`・`body-*-font-style` の表で決める。
//! 斜体は `TextRun` が持たないため `is_italic` で返し、ノードには付けない。字体 (`family`) も同様に反映しない。
//! `script` が `cjk` のときは一段小さい文字 (`body-cjk-size-*`) と広い行の高さ (`cjk-line-height-200`) で、
//! 斜体にはならず、`emphasized`・`strong` はどちらも `extra-bold` になる。

use std::ops::Deref;

use accesskit::Role;
use contixion_design_data::components::BodyPart;
pub use contixion_design_data::components::{BodyOptions, BodyScript, BodySize};

use crate::tokens::{Scale, Theme};
use crate::typography::{self, Script, Style, Weight};
use crate::view::{self, View};

/// SDD の option `family`。生成型の `family` は使わず、ここで定義する (`detail` と同じ扱い)。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BodyFamily {
    #[default]
    SansSerif,
    Serif,
}

/// SDD の option `emphasis` (集合)。生成型は配列の option を持たないため、ここで定義する。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct BodyEmphasis {
    pub emphasized: bool,
    pub strong: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct BodyState {
    options: BodyOptions,
    emphasis: BodyEmphasis,
    family: BodyFamily,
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

    #[must_use]
    pub const fn with_emphasis(mut self, emphasis: BodyEmphasis) -> Self {
        self.emphasis = emphasis;
        self
    }

    #[must_use]
    pub const fn with_family(mut self, family: BodyFamily) -> Self {
        self.family = family;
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

    /// `body-{family,cjk}-{emphasis}-font-weight` の表。`family` によらない。
    const fn weight(&self) -> Weight {
        match (self.script(), self.family) {
            (Script::Cjk, _) if self.emphasis.emphasized || self.emphasis.strong => {
                Weight::ExtraBold
            }
            (Script::Latin, _) if self.emphasis.strong => Weight::Bold,
            _ => Weight::Regular,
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

    /// 行の高さの倍率。`latin` は `line-height-200`、`cjk` は `cjk-line-height-200`。
    #[must_use]
    pub fn line_height(&self, scale: Scale) -> f32 {
        typography::line_height(self.script(), 200, scale)
    }

    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let style = Style {
            font_index: self.font_index(),
            weight: self.weight(),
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
    fn emphasis_follows_the_font_table() {
        let emphasized = BodyEmphasis {
            emphasized: true,
            strong: false,
        };
        let strong = BodyEmphasis {
            emphasized: false,
            strong: true,
        };
        let both = BodyEmphasis {
            emphasized: true,
            strong: true,
        };
        for family in [BodyFamily::SansSerif, BodyFamily::Serif] {
            let base = BodyState::new("t").with_family(family);
            assert_eq!(base.weight(), Weight::Regular);
            assert!(!base.is_italic());
            let latin = base.clone().with_emphasis(emphasized);
            assert_eq!(latin.weight(), Weight::Regular);
            assert!(latin.is_italic());
            assert_eq!(base.clone().with_emphasis(strong).weight(), Weight::Bold);
            let both = base.clone().with_emphasis(both);
            assert_eq!(both.weight(), Weight::Bold);
            assert!(both.is_italic());
            // `cjk` は斜体にならず、`emphasized`・`strong` とも `extra-bold`。
            for emphasis in [emphasized, strong] {
                let cjk = base
                    .clone()
                    .with_script(BodyScript::Cjk)
                    .with_emphasis(emphasis);
                assert_eq!(cjk.weight(), Weight::ExtraBold);
                assert!(!cjk.is_italic());
            }
        }
        // 太さは描画ノードの `TextRun` に反映される。
        let view = BodyState::new("t")
            .with_emphasis(strong)
            .view(Theme::Light, Scale::Desktop);
        assert_eq!(view.text.map(|run| run.weight), Some(700.0));
    }

    #[test]
    fn cjk_mobile_uses_sdd_value() {
        // `font-size-100` の mobile 値は 17。未宣言時は desktop 値 14 に落ちていた。
        let cjk = BodyState::new("t").with_script(BodyScript::Cjk);
        assert!((cjk.font_size(Scale::Mobile) - 17.0).abs() < 0.01);
    }

    #[test]
    fn larger_step_gives_larger_font() {
        let small = BodyState::new("t").with_size(BodySize::Xxs);
        let large = BodyState::new("t").with_size(BodySize::Xxxl);
        assert!(large.font_size(Scale::Desktop) > small.font_size(Scale::Desktop));
    }
}
