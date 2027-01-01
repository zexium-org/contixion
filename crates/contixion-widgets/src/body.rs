//! `BodyState` (SDD `body`). `TextRun` has no italic or family, so italic is only reported by
//! `is_italic`. `cjk` uses smaller sizes, taller lines and no italic.

use std::ops::Deref;

use accesskit::Role;
use contixion_design_data::components::BodyPart;
pub use contixion_design_data::components::{BodyOptions, BodyScript, BodySize};

use crate::tokens::{Scale, Theme};
use crate::typography::{self, Script, Style, Weight};
use crate::view::{self, View};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BodyFamily {
    #[default]
    SansSerif,
    Serif,
}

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

    const fn weight(&self) -> Weight {
        match (self.script(), self.family) {
            (Script::Cjk, _) if self.emphasis.emphasized || self.emphasis.strong => {
                Weight::ExtraBold
            }
            (Script::Latin, _) if self.emphasis.strong => Weight::Bold,
            _ => Weight::Regular,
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
            for emphasis in [emphasized, strong] {
                let cjk = base
                    .clone()
                    .with_script(BodyScript::Cjk)
                    .with_emphasis(emphasis);
                assert_eq!(cjk.weight(), Weight::ExtraBold);
                assert!(!cjk.is_italic());
            }
        }
        let view = BodyState::new("t")
            .with_emphasis(strong)
            .view(Theme::Light, Scale::Desktop);
        assert_eq!(view.text.map(|run| run.weight), Some(700.0));
    }

    #[test]
    fn cjk_mobile_uses_sdd_value() {
        // The mobile value of `font-size-100` is 17; undeclared it fell back to the desktop 14.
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
