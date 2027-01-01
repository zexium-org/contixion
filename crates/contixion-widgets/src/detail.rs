//! `DetailState` (SDD `detail`). `TextRun` has no italic, family or letter spacing; italic is only
//! reported by `is_italic`.

use std::ops::Deref;

use accesskit::Role;
use contixion_design_data::components::DetailPart;
pub use contixion_design_data::components::{DetailOptions, DetailScript, DetailSize};

use crate::tokens::{Scale, Theme};
use crate::typography::{self, Script, Style, Weight};
use crate::view::{self, View};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DetailFamily {
    #[default]
    SansSerif,
    Serif,
}

/// `light` is deprecated in SDD 13.0.0; when set it forces `regular`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DetailEmphasis {
    pub emphasized: bool,
    pub strong: bool,
    pub light: bool,
}

impl DetailEmphasis {
    fn weight(self, family: DetailFamily) -> Weight {
        if self.light {
            Weight::Regular
        } else if self.strong {
            Weight::Bold
        } else if self.emphasized && matches!(family, DetailFamily::SansSerif) {
            Weight::Regular
        } else {
            Weight::Medium
        }
    }

    fn cjk_weight(self) -> Weight {
        if self.strong {
            Weight::ExtraBold
        } else if self.light && self.emphasized {
            Weight::Regular
        } else if self.light {
            Weight::Light
        } else if self.emphasized {
            Weight::ExtraBold
        } else {
            Weight::Bold
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DetailState {
    options: DetailOptions,
    emphasis: DetailEmphasis,
    family: DetailFamily,
    pub text: String,
}

impl Deref for DetailState {
    type Target = DetailOptions;

    fn deref(&self) -> &Self::Target {
        &self.options
    }
}

impl DetailState {
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            ..Self::default()
        }
    }

    #[must_use]
    pub const fn with_size(mut self, size: DetailSize) -> Self {
        self.options.size = size;
        self
    }

    #[must_use]
    pub const fn with_emphasis(mut self, emphasis: DetailEmphasis) -> Self {
        self.emphasis = emphasis;
        self
    }

    #[must_use]
    pub const fn with_family(mut self, family: DetailFamily) -> Self {
        self.family = family;
        self
    }

    #[must_use]
    pub const fn with_script(mut self, script: DetailScript) -> Self {
        self.options.script = script;
        self
    }

    const fn script(&self) -> Script {
        match self.options.script {
            DetailScript::Latin => Script::Latin,
            DetailScript::Cjk => Script::Cjk,
        }
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::Paragraph
    }

    const fn font_index(&self) -> u16 {
        match (self.options.size, self.script()) {
            (DetailSize::Xs, Script::Latin) => 50,
            (DetailSize::Xs, Script::Cjk) => 25,
            (DetailSize::S, Script::Latin) => 75,
            (DetailSize::S, Script::Cjk) => 50,
            (DetailSize::M, Script::Latin) => 100,
            (DetailSize::M, Script::Cjk) => 75,
            (DetailSize::L, Script::Latin) => 200,
            (DetailSize::L, Script::Cjk) => 100,
            (DetailSize::Xl, Script::Latin) => 300,
            (DetailSize::Xl, Script::Cjk) => 200,
        }
    }

    fn weight(&self) -> Weight {
        match self.script() {
            Script::Latin => self.emphasis.weight(self.family),
            Script::Cjk => self.emphasis.cjk_weight(),
        }
    }

    #[must_use]
    pub const fn is_italic(&self) -> bool {
        self.emphasis.emphasized && matches!(self.script(), Script::Latin)
    }

    #[must_use]
    pub fn font_size(&self, scale: Scale) -> f32 {
        typography::font_size(self.font_index(), scale)
    }

    #[must_use]
    pub fn line_height(&self, scale: Scale) -> f32 {
        typography::line_height(self.script(), 100, scale)
    }

    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let style = Style {
            font_index: self.font_index(),
            weight: self.weight(),
            color: view::token_color("detail-color", theme, scale),
            margin: (0.888_888_9, 0.25),
        };
        let height = self.font_size(scale) * self.line_height(scale);
        typography::run(&self.text.to_uppercase(), &style, scale)
            .height(height)
            .target(DetailPart::Text as u32)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const fn emphasis(emphasized: bool, strong: bool, light: bool) -> DetailEmphasis {
        DetailEmphasis {
            emphasized,
            strong,
            light,
        }
    }

    #[test]
    fn draws_one_text_node() {
        let view = DetailState::new("text").view(Theme::Light, Scale::Desktop);
        assert_eq!(view.node_count(), 1);
    }

    #[test]
    fn text_is_uppercase() {
        let view = DetailState::new("Detail text").view(Theme::Light, Scale::Desktop);
        assert_eq!(
            view.text.map(|run| run.text),
            Some("DETAIL TEXT".to_owned())
        );
    }

    #[test]
    fn larger_step_gives_larger_font() {
        let small = DetailState::new("t").with_size(DetailSize::Xs);
        let large = DetailState::new("t").with_size(DetailSize::Xl);
        assert!(large.font_size(Scale::Desktop) > small.font_size(Scale::Desktop));
    }

    #[test]
    fn weight_follows_the_token_table() {
        let cases = [
            (
                DetailFamily::SansSerif,
                emphasis(false, false, false),
                Weight::Medium,
            ),
            (
                DetailFamily::SansSerif,
                emphasis(true, false, false),
                Weight::Regular,
            ),
            (
                DetailFamily::SansSerif,
                emphasis(false, true, false),
                Weight::Bold,
            ),
            (
                DetailFamily::SansSerif,
                emphasis(true, true, false),
                Weight::Bold,
            ),
            (
                DetailFamily::Serif,
                emphasis(false, false, false),
                Weight::Medium,
            ),
            (
                DetailFamily::Serif,
                emphasis(true, false, false),
                Weight::Medium,
            ),
            (
                DetailFamily::Serif,
                emphasis(false, true, false),
                Weight::Bold,
            ),
            (
                DetailFamily::Serif,
                emphasis(true, true, false),
                Weight::Bold,
            ),
            (
                DetailFamily::SansSerif,
                emphasis(false, true, true),
                Weight::Regular,
            ),
            (
                DetailFamily::Serif,
                emphasis(true, true, true),
                Weight::Regular,
            ),
        ];
        for (family, emphasis, expected) in cases {
            let state = DetailState::new("t")
                .with_family(family)
                .with_emphasis(emphasis);
            assert_eq!(state.weight(), expected, "{family:?} {emphasis:?}");
        }
    }

    #[test]
    fn cjk_is_smaller_bolder_with_wider_line_height() {
        let latin = DetailState::new("t");
        let cjk = latin.clone().with_script(DetailScript::Cjk);
        assert_eq!(cjk.options.script, DetailScript::Cjk);
        assert!(cjk.font_size(Scale::Desktop) < latin.font_size(Scale::Desktop));
        assert!(cjk.line_height(Scale::Desktop) > latin.line_height(Scale::Desktop));
        assert_eq!(cjk.weight(), Weight::Bold);
    }

    #[test]
    fn italic_follows_the_font_style_table() {
        for family in [DetailFamily::SansSerif, DetailFamily::Serif] {
            let emphasized = DetailState::new("t")
                .with_family(family)
                .with_emphasis(emphasis(true, false, false));
            assert!(emphasized.is_italic());
            assert!(!emphasized.with_script(DetailScript::Cjk).is_italic());
            let plain = DetailState::new("t").with_family(family);
            assert!(!plain.is_italic());
        }
        // The mobile value of `cjk` `xs` (`font-size-25`) is 12; undeclared it fell back to the
        // desktop 10.
        let cjk = DetailState::new("t")
            .with_size(DetailSize::Xs)
            .with_script(DetailScript::Cjk);
        assert!((cjk.font_size(Scale::Mobile) - 12.0).abs() < 0.01);
    }

    #[test]
    fn cjk_weight_follows_the_token_table() {
        let cases = [
            (emphasis(false, false, false), Weight::Bold),
            (emphasis(true, false, false), Weight::ExtraBold),
            (emphasis(false, true, false), Weight::ExtraBold),
            (emphasis(false, false, true), Weight::Light),
            (emphasis(true, false, true), Weight::Regular),
            (emphasis(false, true, true), Weight::ExtraBold),
        ];
        for (emphasis, expected) in cases {
            let state = DetailState::new("t")
                .with_emphasis(emphasis)
                .with_script(DetailScript::Cjk);
            assert_eq!(state.weight(), expected, "{emphasis:?}");
        }
    }
}
