//! `IllustratedMessage` ウィジェット (SDD `illustrated-message` 準拠)。挿絵、見出し、説明を中央に積む空状態の表示。
//!
//! 見出しと説明の文字は `illustrated-message-{small,medium,large}-{title,body}-font-size`。
//! `script` が `cjk` のときは見出しだけ一段小さい (`illustrated-message-{small,medium,large}-cjk-title-font-size`)。
//! 説明には `cjk` の行がないため変わらない。`illustration`, `orientation`, 操作ラベルは未対応。
//! 最大幅は `illustrated-message-maximum-width`。
//! 挿絵は呼び出し側が `View` で渡す (画像の描画は Q4)。

use std::ops::{Deref, DerefMut};

use crate::tokens::{Scale, Theme};
use accesskit::Role;
use contixion_design_data::components::IllustratedMessagePart;
pub use contixion_design_data::components::{
    IllustratedMessageOptions, IllustratedMessageScript, IllustratedMessageSize,
};

use crate::common::token_length;
use crate::view::{self, View};

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct IllustratedMessageState {
    pub options: IllustratedMessageOptions,
}

impl Deref for IllustratedMessageState {
    type Target = IllustratedMessageOptions;
    fn deref(&self) -> &Self::Target {
        &self.options
    }
}

impl DerefMut for IllustratedMessageState {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.options
    }
}

impl IllustratedMessageState {
    #[must_use]
    pub fn new(heading: impl Into<String>, description: impl Into<String>) -> Self {
        Self {
            options: IllustratedMessageOptions {
                title: Some(heading.into()),
                description: Some(description.into()),
                ..IllustratedMessageOptions::default()
            },
        }
    }

    #[must_use]
    pub const fn with_size(mut self, size: IllustratedMessageSize) -> Self {
        self.options.size = size;
        self
    }

    #[must_use]
    pub const fn with_script(mut self, script: IllustratedMessageScript) -> Self {
        self.options.script = script;
        self
    }

    const fn is_cjk(&self) -> bool {
        matches!(self.options.script, IllustratedMessageScript::Cjk)
    }

    /// 見出しと説明の文字の大きさ。
    #[must_use]
    pub fn font_sizes(&self, scale: Scale) -> [f32; 2] {
        let (title, body) = match (self.options.size, self.is_cjk()) {
            (IllustratedMessageSize::S, false) => (
                ("illustrated-message-small-title-font-size", 16.0),
                ("illustrated-message-small-body-font-size", 12.0),
            ),
            (IllustratedMessageSize::S, true) => (
                ("illustrated-message-small-cjk-title-font-size", 14.0),
                ("illustrated-message-small-body-font-size", 12.0),
            ),
            (IllustratedMessageSize::M, false) => (
                ("illustrated-message-medium-title-font-size", 20.0),
                ("illustrated-message-medium-body-font-size", 14.0),
            ),
            (IllustratedMessageSize::M, true) => (
                ("illustrated-message-medium-cjk-title-font-size", 18.0),
                ("illustrated-message-medium-body-font-size", 14.0),
            ),
            (IllustratedMessageSize::L, false) => (
                ("illustrated-message-large-title-font-size", 22.0),
                ("illustrated-message-large-body-font-size", 14.0),
            ),
            (IllustratedMessageSize::L, true) => (
                ("illustrated-message-large-cjk-title-font-size", 20.0),
                ("illustrated-message-large-body-font-size", 14.0),
            ),
        };
        [
            token_length(title.0, scale, title.1),
            token_length(body.0, scale, body.1),
        ]
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::Group
    }

    /// `illustration` の下に見出しと説明を置く。
    #[must_use]
    pub fn view_with(&self, theme: Theme, scale: Scale, illustration: View) -> View {
        let [title, body] = self.font_sizes(scale);
        let color = view::content_color(theme, scale, false);
        View::column()
            .max_width(token_length(
                "illustrated-message-maximum-width",
                scale,
                380.0,
            ))
            .gap(8.0)
            .align_center()
            .target(IllustratedMessagePart::Container as u32)
            .with(illustration.target(IllustratedMessagePart::Illustration as u32))
            .with(
                View::text(
                    self.title.as_deref().unwrap_or_default(),
                    title,
                    700.0,
                    color,
                )
                .target(IllustratedMessagePart::Title as u32),
            )
            .with(
                View::text(
                    self.description.as_deref().unwrap_or_default(),
                    body,
                    400.0,
                    color,
                )
                .target(IllustratedMessagePart::Description as u32),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn targets(view: &View, out: &mut Vec<u32>) {
        if let Some(target) = view.target {
            out.push(target);
        }
        for child in &view.children {
            targets(child, out);
        }
    }

    #[test]
    fn cjk_shrinks_title_only() {
        let latin = IllustratedMessageState::new("title", "body");
        let cjk = latin.clone().with_script(IllustratedMessageScript::Cjk);
        assert_eq!(cjk.options.script, IllustratedMessageScript::Cjk);
        let [latin_title, latin_body] = latin.font_sizes(Scale::Desktop);
        let [cjk_title, cjk_body] = cjk.font_sizes(Scale::Desktop);
        assert!(cjk_title < latin_title);
        assert!((cjk_body - latin_body).abs() < 0.01);
    }

    #[test]
    fn cjk_title_sizes_follow_scale() {
        // `illustrated-message-{small,medium,large}-cjk-title-font-size` の SDD 値。
        // 未宣言時はフォールバックの desktop 値が mobile でも効いていた。
        let expected = [
            (IllustratedMessageSize::S, 14.0, 15.0),
            (IllustratedMessageSize::M, 18.0, 19.0),
            (IllustratedMessageSize::L, 20.0, 22.0),
        ];
        for (size, desktop, mobile) in expected {
            let cjk = IllustratedMessageState::new("title", "body")
                .with_size(size)
                .with_script(IllustratedMessageScript::Cjk);
            assert!((cjk.font_sizes(Scale::Desktop)[0] - desktop).abs() < 0.01);
            assert!((cjk.font_sizes(Scale::Mobile)[0] - mobile).abs() < 0.01);
        }
    }

    #[test]
    fn parts_are_targeted() {
        let view = IllustratedMessageState::new("title", "body").view_with(
            Theme::Light,
            Scale::Desktop,
            View::boxed().size(96.0, 96.0),
        );
        let mut found = Vec::new();
        targets(&view, &mut found);
        for part in [
            IllustratedMessagePart::Container,
            IllustratedMessagePart::Illustration,
            IllustratedMessagePart::Title,
            IllustratedMessagePart::Description,
        ] {
            assert!(found.contains(&(part as u32)), "{part:?}");
        }
    }
}
