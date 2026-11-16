//! Accordion ウィジェット。

use crate::common::resolve_color_or;
use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_icons::IconName;
use contixion_tokens::{Scale, Theme, TokenName, TokenValue, resolve};

use crate::Size;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccordionItem {
    pub title: String,
    pub content: String,
}

impl AccordionItem {
    #[must_use]
    pub fn new(title: impl Into<String>, content: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            content: content.into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccordionState {
    pub items: Vec<AccordionItem>,
    pub open_indexes: Vec<usize>,
    pub size: Size,
    pub disabled: bool,
}

impl Default for AccordionState {
    fn default() -> Self {
        Self {
            items: Vec::new(),
            open_indexes: Vec::new(),
            size: Size::M,
            disabled: false,
        }
    }
}

impl AccordionState {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn header_height(&self, scale: Scale) -> f32 {
        match resolve(TokenName::ComponentHeight100, Theme::Light, scale) {
            Some(TokenValue::Length(v)) => v,
            _ => 32.0,
        }
    }

    #[must_use]
    pub fn corner_radius(&self, scale: Scale) -> f32 {
        match resolve(TokenName::CornerRadius100, Theme::Light, scale) {
            Some(TokenValue::Length(v)) => v,
            _ => 4.0,
        }
    }

    #[must_use]
    pub fn divider_thickness(&self, scale: Scale) -> f32 {
        match resolve(TokenName::DividerThicknessSmall, Theme::Light, scale) {
            Some(TokenValue::Length(v)) => v,
            _ => 1.0,
        }
    }

    #[must_use]
    pub fn content_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        resolve_color_or(
            Some(TokenName::NeutralContentColorDefault),
            theme,
            scale,
            [0.15, 0.15, 0.15, 1.0],
        )
    }

    #[must_use]
    pub fn hover_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        resolve_color_or(
            Some(TokenName::NeutralContentColorHover),
            theme,
            scale,
            [0.07, 0.07, 0.07, 1.0],
        )
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::Region
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AccordionAction {
    Toggle(usize),
    SetDisabled(bool),
}

pub struct Accordion;

impl Reducer for Accordion {
    type State = AccordionState;
    type Action = AccordionAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            AccordionAction::Toggle(idx) => {
                if !state.disabled {
                    if let Some(pos) = state.open_indexes.iter().position(|&i| i == idx) {
                        state.open_indexes.remove(pos);
                    } else {
                        state.open_indexes.push(idx);
                        state.open_indexes.sort_unstable();
                    }
                }
            }
            AccordionAction::SetDisabled(disabled) => {
                state.disabled = disabled;
            }
        }
        Effect::none()
    }
}

use crate::view::{self, View};

impl AccordionState {
    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let fs = view::font(self.size, scale);
        let fg = self.content_color(theme, scale);
        let line = view::gray(200, theme, scale);
        let mut v = View::column().min_width(240.0).stretch();
        for (i, item) in self.items.iter().enumerate() {
            let open = self.open_indexes.contains(&i);
            v = v.with(
                View::row()
                    .min_height(self.header_height(scale))
                    .pad_x(12.0)
                    .gap(8.0)
                    .align_center()
                    .with(View::icon(
                        if open {
                            IconName::ChevronDown
                        } else {
                            IconName::ChevronRight
                        },
                        fs * 1.2,
                        fg,
                    ))
                    .with(View::text(item.title.clone(), fs, 700.0, fg)),
            );
            if open {
                v = v.with(View::row().pad(32.0, 4.0, 12.0, 12.0).with(View::text(
                    item.content.clone(),
                    fs,
                    400.0,
                    fg,
                )));
            }
            v = v.with(
                View::boxed()
                    .height(self.divider_thickness(scale))
                    .fill(line),
            );
        }
        v
    }
}
