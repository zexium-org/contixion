//! `HeadingState` ウィジェット (SDD `heading` 準拠)。階層を作る見出し文字。
//!
//! 文字の大きさは `font-size-*`、色は `gray-900` (`heading-color`)。
//! 字の太さと斜体は `weight`・`emphasis`・`family`・`script` から
//! `heading-*-font-weight`・`heading-*-font-style` の表で決める。斜体は `TextRun` が持たないため
//! `is_italic` で返し、ノードには付けない。字体 (`family`) も同様に反映しない。
//! `script` が `cjk` のときは一段小さい文字 (`heading-cjk-size-*`、`xxs` は同じ) で、斜体にはならない。
//! 既定の太さは `weight` によらず `extra-bold` (`heading-cjk-font-weight`) だが、
//! `emphasized`・`strong` は `black` になる。非推奨の `light` は `weight` より優先する (SDD に併用行がない)。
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

/// SDD の option `family`。生成型の `family` は使わず、ここで定義する (`detail` と同じ扱い)。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum HeadingFamily {
    #[default]
    SansSerif,
    Serif,
}

/// SDD の option `emphasis` (集合)。生成型は配列の option を持たないため、ここで定義する。
///
/// `light` は SDD 13.0.0 で非推奨。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct HeadingEmphasis {
    pub emphasized: bool,
    pub strong: bool,
    pub light: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct HeadingState {
    options: HeadingOptions,
    emphasis: HeadingEmphasis,
    family: HeadingFamily,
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

    #[must_use]
    pub const fn with_emphasis(mut self, emphasis: HeadingEmphasis) -> Self {
        self.emphasis = emphasis;
        self
    }

    #[must_use]
    pub const fn with_family(mut self, family: HeadingFamily) -> Self {
        self.family = family;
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

    /// `heading-{family,cjk}-{weight,emphasis}-font-weight` の表。
    const fn weight(&self) -> Weight {
        let emphasis = self.emphasis;
        match self.script() {
            Script::Cjk if emphasis.light && emphasis.strong => Weight::ExtraBold,
            Script::Cjk if emphasis.light && emphasis.emphasized => Weight::Regular,
            Script::Cjk if emphasis.light => Weight::Light,
            Script::Cjk if emphasis.emphasized || emphasis.strong => Weight::Black,
            // `cjk` の既定は `weight` によらず `extra-bold`。
            Script::Cjk => Weight::ExtraBold,
            Script::Latin if emphasis.light && emphasis.strong => Weight::Bold,
            Script::Latin if emphasis.light => match self.family {
                HeadingFamily::SansSerif => Weight::Light,
                HeadingFamily::Serif => Weight::Regular,
            },
            Script::Latin if emphasis.strong => Weight::Black,
            Script::Latin => match (self.options.weight, self.family) {
                (HeadingWeight::Heavy, _) => Weight::Black,
                (HeadingWeight::Default, HeadingFamily::SansSerif) => Weight::ExtraBold,
                (HeadingWeight::Default, HeadingFamily::Serif) => Weight::Bold,
            },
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
    fn emphasis_and_family_follow_the_font_table() {
        let emphasized = HeadingEmphasis {
            emphasized: true,
            strong: false,
            light: false,
        };
        let strong = HeadingEmphasis {
            emphasized: false,
            strong: true,
            light: false,
        };
        let light = HeadingEmphasis {
            emphasized: false,
            strong: false,
            light: true,
        };
        let sans = HeadingState::new("t");
        assert_eq!(sans.weight(), Weight::ExtraBold);
        assert!(!sans.is_italic());
        let serif = sans.clone().with_family(HeadingFamily::Serif);
        assert_eq!(serif.weight(), Weight::Bold);
        assert_eq!(
            serif.clone().with_weight(HeadingWeight::Heavy).weight(),
            Weight::Black
        );
        let latin = sans.clone().with_emphasis(emphasized);
        assert_eq!(latin.weight(), Weight::ExtraBold);
        assert!(latin.is_italic());
        assert_eq!(sans.clone().with_emphasis(strong).weight(), Weight::Black);
        assert_eq!(serif.clone().with_emphasis(strong).weight(), Weight::Black);
        assert_eq!(sans.clone().with_emphasis(light).weight(), Weight::Light);
        assert_eq!(serif.with_emphasis(light).weight(), Weight::Regular);
        // `cjk` は斜体にならず、`emphasized`・`strong` とも `black`。
        for emphasis in [emphasized, strong] {
            let cjk = sans
                .clone()
                .with_script(HeadingScript::Cjk)
                .with_emphasis(emphasis);
            assert_eq!(cjk.weight(), Weight::Black);
            assert!(!cjk.is_italic());
        }
        let cjk_light = sans
            .clone()
            .with_script(HeadingScript::Cjk)
            .with_emphasis(light);
        assert_eq!(cjk_light.weight(), Weight::Light);
        let view = sans
            .with_emphasis(strong)
            .view(Theme::Light, Scale::Desktop);
        assert_eq!(view.text.map(|run| run.weight), Some(900.0));
    }

    #[test]
    fn cjk_mobile_uses_sdd_value() {
        // `xl` の `cjk` は `font-size-800` で、mobile 値は 39。未宣言時は desktop 値 32 に落ちていた。
        let cjk = HeadingState::new("t")
            .with_size(HeadingSize::Xl)
            .with_script(HeadingScript::Cjk);
        assert!((cjk.font_size(Scale::Mobile) - 39.0).abs() < 0.01);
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
