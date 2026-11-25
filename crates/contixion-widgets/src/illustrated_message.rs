//! `IllustratedMessage` ウィジェット (SDD `illustrated-message` 準拠)。挿絵、見出し、説明を中央に積む空状態の表示。
//!
//! 見出しと説明の文字は `illustrated-message-{small,medium,large}-{title,body}-font-size`。
//! `script`, `illustration`, `orientation`, 操作ラベルは未対応。最大幅は `illustrated-message-maximum-width`。
//! 挿絵は呼び出し側が `View` で渡す (画像の描画は Q4)。

use std::ops::{Deref, DerefMut};

use crate::tokens::{Scale, Theme};
use accesskit::Role;
use contixion_design_data::components::{IllustratedMessageOptions, IllustratedMessageSize};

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

    /// 見出しと説明の文字の大きさ。
    #[must_use]
    pub fn font_sizes(&self, scale: Scale) -> [f32; 2] {
        let (title, body) = match self.options.size {
            IllustratedMessageSize::S => (
                ("illustrated-message-small-title-font-size", 16.0),
                ("illustrated-message-small-body-font-size", 12.0),
            ),
            IllustratedMessageSize::M => (
                ("illustrated-message-medium-title-font-size", 20.0),
                ("illustrated-message-medium-body-font-size", 14.0),
            ),
            IllustratedMessageSize::L => (
                ("illustrated-message-large-title-font-size", 22.0),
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
            .with(illustration)
            .with(View::text(
                self.title.as_deref().unwrap_or_default(),
                title,
                700.0,
                color,
            ))
            .with(View::text(
                self.description.as_deref().unwrap_or_default(),
                body,
                400.0,
                color,
            ))
    }
}
