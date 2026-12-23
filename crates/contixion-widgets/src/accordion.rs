//! Accordion ウィジェット (SDD 準拠)。
//!
//! SDD の `items`, `is_open`, `content`, `is_multiple` は未対応。項目は `items` と `open_indexes` が保持する。

use contixion_design_data::components::{AccordionDensity, AccordionSize};
use std::ops::{Deref, DerefMut};

use crate::common::resolve_color_or;
use crate::tokens::{Scale, Theme, TokenName, TokenValue, resolve};
use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_design_data::components::AccordionOptions;
use contixion_icons::IconName;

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

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct AccordionState {
    pub options: AccordionOptions,
    pub items: Vec<AccordionItem>,
    pub open_indexes: Vec<usize>,
    pub hovered: Option<usize>,
    pub focused: Option<usize>,
    pub active: Option<usize>,
}

impl Deref for AccordionState {
    type Target = AccordionOptions;
    fn deref(&self) -> &Self::Target {
        &self.options
    }
}

impl DerefMut for AccordionState {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.options
    }
}

impl AccordionState {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn with_options(mut self, options: AccordionOptions) -> Self {
        self.options = options;
        self
    }

    #[must_use]
    pub fn with_item(mut self, item: AccordionItem) -> Self {
        self.items.push(item);
        self
    }

    #[must_use]
    pub fn with_items(mut self, items: impl IntoIterator<Item = AccordionItem>) -> Self {
        self.items = items.into_iter().collect();
        self
    }

    #[must_use]
    pub fn with_open_indexes(mut self, indexes: impl IntoIterator<Item = usize>) -> Self {
        self.open_indexes = indexes.into_iter().collect();
        self.open_indexes.sort_unstable();
        self.open_indexes.dedup();
        self
    }

    #[must_use]
    pub const fn with_density(mut self, density: AccordionDensity) -> Self {
        self.options.density = density;
        self
    }

    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.options.is_disabled = disabled;
        self
    }

    #[must_use]
    pub const fn with_quiet(mut self, quiet: bool) -> Self {
        self.options.is_quiet = quiet;
        self
    }

    #[must_use]
    pub fn with_size(mut self, size: impl Into<AccordionSize>) -> Self {
        self.options.size = size.into();
        self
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
        match resolve(TokenName::BarThickness2xSmall, Theme::Light, scale) {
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
    pub const fn role(&self) -> Role {
        Role::Region
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AccordionAction {
    Toggle(usize),
    SetHovered(Option<usize>),
    SetFocused(Option<usize>),
    SetActive(Option<usize>),
    SetDisabled(bool),
}

pub struct Accordion;

impl Reducer for Accordion {
    type State = AccordionState;
    type Action = AccordionAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            AccordionAction::Toggle(idx) => {
                if !state.is_disabled {
                    if let Some(pos) = state.open_indexes.iter().position(|&i| i == idx) {
                        state.open_indexes.remove(pos);
                    } else {
                        state.open_indexes.push(idx);
                        state.open_indexes.sort_unstable();
                    }
                }
            }
            AccordionAction::SetHovered(index) => {
                state.hovered = index.filter(|_| !state.is_disabled);
            }
            AccordionAction::SetFocused(index) => {
                state.focused = index.filter(|_| !state.is_disabled);
            }
            AccordionAction::SetActive(index) => {
                state.active = index.filter(|_| !state.is_disabled);
            }
            AccordionAction::SetDisabled(disabled) => {
                state.options.is_disabled = disabled;
                if disabled {
                    state.hovered = None;
                    state.focused = None;
                    state.active = None;
                }
            }
        }
        Effect::none()
    }
}

use crate::view::{self, View};

impl AccordionState {
    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let fs = view::font(Size::from(self.options.size), scale);
        let disabled = self.options.is_disabled;
        let fg = if disabled {
            view::content_color(theme, scale, true)
        } else {
            self.content_color(theme, scale)
        };
        let line = view::gray(200, theme, scale);
        let radius = self.corner_radius(scale);
        let mut v = View::column().min_width(240.0).stretch();
        for (i, item) in self.items.iter().enumerate() {
            let open = self.open_indexes.contains(&i);
            let state =
                view::Interaction::at(i, (self.hovered, self.focused, self.active)).when(!disabled);
            let head = state.content_color(theme, scale, disabled);
            v = v.with(
                View::row()
                    .min_height(self.header_height(scale))
                    .pad_x(12.0 - view::RING_WIDTH)
                    .gap(8.0)
                    .align_center()
                    .radius(radius)
                    .border(view::RING_WIDTH, state.ring_color(theme, scale))
                    .with(View::icon(
                        if open {
                            IconName::ChevronDown
                        } else {
                            IconName::ChevronRight
                        },
                        fs * 1.2,
                        head,
                    ))
                    .with(View::text(item.title.clone(), fs, 700.0, head)),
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
