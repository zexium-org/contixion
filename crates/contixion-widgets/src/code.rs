//! `CodeState` (SDD `code`). `TextRun` has no family or italic, so monospace is not applied and
//! italic is only reported by `is_italic`.

use std::ops::Deref;

use accesskit::Role;
use contixion_design_data::components::CodePart;
pub use contixion_design_data::components::{CodeOptions, CodeScript, CodeSize};

use crate::tokens::{Scale, Theme};
use crate::typography::{self, Script, Style, Weight};
use crate::view::{self, View};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CodeEmphasis {
    pub emphasized: bool,
    pub strong: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CodeState {
    options: CodeOptions,
    emphasis: CodeEmphasis,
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
    pub const fn with_script(mut self, script: CodeScript) -> Self {
        self.options.script = script;
        self
    }

    #[must_use]
    pub const fn with_emphasis(mut self, emphasis: CodeEmphasis) -> Self {
        self.emphasis = emphasis;
        self
    }

    const fn script(&self) -> Script {
        match self.options.script {
            CodeScript::Latin => Script::Latin,
            CodeScript::Cjk => Script::Cjk,
        }
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::Code
    }

    const fn font_index(&self) -> u16 {
        match self.options.size {
            CodeSize::Xs => 75,
            CodeSize::S => 100,
            CodeSize::M => 200,
            CodeSize::L => 300,
            CodeSize::Xl => 400,
        }
    }

    const fn weight(&self) -> Weight {
        if self.emphasis.strong
            || (self.emphasis.emphasized && matches!(self.script(), Script::Cjk))
        {
            Weight::Bold
        } else {
            Weight::Regular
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
            margin: (0.0, 0.0),
        };
        let height = self.font_size(scale) * self.line_height(scale);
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
    fn cjk_keeps_size_with_wider_line_height() {
        let latin = CodeState::new("t");
        let cjk = latin.clone().with_script(CodeScript::Cjk);
        assert_eq!(cjk.options.script, CodeScript::Cjk);
        assert!((cjk.font_size(Scale::Desktop) - latin.font_size(Scale::Desktop)).abs() < 0.01);
        assert!(cjk.line_height(Scale::Desktop) > latin.line_height(Scale::Desktop));
    }

    #[test]
    fn emphasis_follows_the_font_table() {
        let emphasized = CodeEmphasis {
            emphasized: true,
            strong: false,
        };
        let strong = CodeEmphasis {
            emphasized: false,
            strong: true,
        };
        let base = CodeState::new("t");
        assert_eq!(base.weight(), Weight::Regular);
        assert!(!base.is_italic());
        let latin = base.clone().with_emphasis(emphasized);
        assert_eq!(latin.weight(), Weight::Regular);
        assert!(latin.is_italic());
        assert_eq!(base.clone().with_emphasis(strong).weight(), Weight::Bold);
        for emphasis in [emphasized, strong] {
            let cjk = base
                .clone()
                .with_script(CodeScript::Cjk)
                .with_emphasis(emphasis);
            assert_eq!(cjk.weight(), Weight::Bold);
            assert!(!cjk.is_italic());
        }
        let view = base
            .with_emphasis(strong)
            .view(Theme::Light, Scale::Desktop);
        assert_eq!(view.text.map(|run| run.weight), Some(700.0));
    }

    #[test]
    fn larger_step_gives_larger_font() {
        let small = CodeState::new("t").with_size(CodeSize::Xs);
        let large = CodeState::new("t").with_size(CodeSize::Xl);
        assert!(large.font_size(Scale::Desktop) > small.font_size(Scale::Desktop));
    }
}
