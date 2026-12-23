//! `FieldLabel` ウィジェット (SDD 準拠)。

use contixion_design_data::components::{
    FieldLabelLabelPosition, FieldLabelNecessityIndicator, FieldLabelSize, FieldLabelStaticColor,
};
use std::ops::{Deref, DerefMut};

use accesskit::Role;
use contixion_core::{Effect, Reducer};
pub use contixion_design_data::components::FieldLabelOptions;
use contixion_icons::IconName;

use crate::common::{Size, resolve_color_or, resolve_length_or};
use crate::tokens::{Scale, Theme, TokenName, token_by_name};
use crate::view::{self, View};

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FieldLabelState {
    pub options: FieldLabelOptions,
}

impl Deref for FieldLabelState {
    type Target = FieldLabelOptions;

    fn deref(&self) -> &Self::Target {
        &self.options
    }
}

impl DerefMut for FieldLabelState {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.options
    }
}

impl FieldLabelState {
    #[must_use]
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            options: FieldLabelOptions {
                label: Some(label.into()),
                ..FieldLabelOptions::default()
            },
        }
    }

    #[must_use]
    pub fn with_options(mut self, options: FieldLabelOptions) -> Self {
        self.options = options;
        self
    }

    #[must_use]
    pub fn with_label(mut self, label: impl Into<String>) -> Self {
        self.options.label = Some(label.into());
        self
    }

    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.options.is_disabled = disabled;
        self
    }

    #[must_use]
    pub const fn with_required(mut self, required: bool) -> Self {
        self.options.is_required = required;
        self
    }

    #[must_use]
    pub const fn with_label_position(mut self, position: FieldLabelLabelPosition) -> Self {
        self.options.label_position = position;
        self
    }

    #[must_use]
    pub const fn with_necessity_indicator(
        mut self,
        indicator: FieldLabelNecessityIndicator,
    ) -> Self {
        self.options.necessity_indicator = indicator;
        self
    }

    #[must_use]
    pub fn with_size(mut self, size: impl Into<FieldLabelSize>) -> Self {
        self.options.size = size.into();
        self
    }

    #[must_use]
    pub const fn with_static_color(mut self, static_color: FieldLabelStaticColor) -> Self {
        self.options.static_color = Some(static_color);
        self
    }

    fn step(&self) -> Size {
        Size::from(self.options.size)
    }

    #[must_use]
    pub fn min_height(&self, scale: Scale) -> f32 {
        let step = self.step();
        let token = step.pick([
            TokenName::ComponentHeight75,
            TokenName::ComponentHeight75,
            TokenName::ComponentHeight100,
            TokenName::ComponentHeight200,
        ]);
        resolve_length_or(
            Some(token),
            Theme::Light,
            scale,
            step.pick([24.0, 24.0, 32.0, 40.0]),
        )
    }

    /// 必須の記号 (`UiAsterisk`) の一辺。
    #[must_use]
    pub fn asterisk_icon_size(&self, scale: Scale) -> f32 {
        let (token, fallback) = self.step().pick([
            (TokenName::AsteriskIconSize75, 8.0),
            (TokenName::AsteriskIconSize100, 8.0),
            (TokenName::AsteriskIconSize200, 10.0),
            (TokenName::AsteriskIconSize300, 10.0),
        ]);
        resolve_length_or(Some(token), Theme::Light, scale, fallback)
    }

    #[must_use]
    pub fn text_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        if self.is_disabled {
            resolve_color_or(
                Some(TokenName::DisabledContentColor),
                theme,
                scale,
                [0.55, 0.55, 0.55, 1.0],
            )
        } else {
            resolve_color_or(
                Some(TokenName::NeutralSubduedContentColorDefault),
                theme,
                scale,
                [0.4, 0.4, 0.4, 1.0],
            )
        }
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::Label
    }

    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let row = View::row()
            .min_height(self.min_height(scale))
            .gap(2.0)
            .align_center()
            .with(View::text(
                self.label.as_deref().unwrap_or_default(),
                view::font(self.step(), scale),
                400.0,
                self.text_color(theme, scale),
            ));
        if self.is_required {
            let negative = resolve_color_or(
                token_by_name("negative-color-900"),
                theme,
                scale,
                [0.85, 0.1, 0.1, 1.0],
            );
            row.with(View::icon(
                IconName::UiAsterisk,
                self.asterisk_icon_size(scale),
                negative,
            ))
        } else {
            row
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FieldLabelAction {
    SetLabel(String),
    SetDisabled(bool),
    SetRequired(bool),
}

#[derive(Debug, Default, Clone, Copy)]
pub struct FieldLabel;

impl Reducer for FieldLabel {
    type State = FieldLabelState;
    type Action = FieldLabelAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            FieldLabelAction::SetLabel(label) => state.options.label = Some(label),
            FieldLabelAction::SetDisabled(disabled) => state.options.is_disabled = disabled,
            FieldLabelAction::SetRequired(required) => state.options.is_required = required,
        }
        Effect::none()
    }
}
