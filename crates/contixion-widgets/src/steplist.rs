//! `Steplist` (SDD `steplist`).
//!
//! Step states derive from `current`, replacing SDD `items[].stepState` and `currentStep`.
//! Only completed steps are selectable. `steplist-*` tokens are missing from the dataset (S15),
//! so values from `platform.tokens.json` are constants.

use std::cmp::Ordering;
use std::ops::Deref;

use accesskit::Role;
use contixion_core::{Effect, Reducer};
pub use contixion_design_data::components::{
    SteplistOptions, SteplistOrientation, SteplistSize, SteplistVariant,
};
use contixion_icons::IconName;

use crate::common::{Size, token_length};
use crate::tokens::{Scale, Theme};
use crate::view::{self, View};

const VISUAL_SIZE: [f32; 4] = [8.0, 16.0, 24.0, 32.0];
const STEP_WIDTH: [f32; 4] = [46.0, 54.0, 70.0, 78.0];
const STEP_TO_TRACK: [f32; 4] = [6.0, 7.0, 8.0, 9.0];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StepItem {
    pub label: String,
    pub disabled: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StepPhase {
    Completed,
    Current,
    Incomplete,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SteplistState {
    options: SteplistOptions,
    items: Vec<StepItem>,
    current: usize,
    hovered: Option<usize>,
    focused: Option<usize>,
}

impl Deref for SteplistState {
    type Target = SteplistOptions;

    fn deref(&self) -> &Self::Target {
        &self.options
    }
}

#[derive(Debug, Clone, Copy)]
struct Ctx {
    size: Size,
    vertical: bool,
    theme: Theme,
    scale: Scale,
}

impl SteplistState {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn with_step(mut self, label: impl Into<String>) -> Self {
        self.items.push(StepItem {
            label: label.into(),
            disabled: false,
        });
        self
    }

    #[must_use]
    pub fn with_current(mut self, current: usize) -> Self {
        self.current = current;
        self.current = self.current();
        self
    }

    #[must_use]
    pub fn with_size(mut self, size: Size) -> Self {
        self.options.size = size.into();
        self
    }

    #[must_use]
    pub const fn with_variant(mut self, variant: SteplistVariant) -> Self {
        self.options.variant = variant;
        self
    }

    #[must_use]
    pub const fn with_orientation(mut self, orientation: SteplistOrientation) -> Self {
        self.options.orientation = orientation;
        self
    }

    #[must_use]
    pub fn items(&self) -> &[StepItem] {
        &self.items
    }

    #[must_use]
    pub fn current(&self) -> usize {
        self.items
            .len()
            .checked_sub(1)
            .map_or(0, |last| self.current.min(last))
    }

    #[must_use]
    pub const fn focused(&self) -> Option<usize> {
        self.focused
    }

    #[must_use]
    pub fn phase(&self, index: usize) -> StepPhase {
        match index.cmp(&self.current()) {
            Ordering::Less => StepPhase::Completed,
            Ordering::Equal => StepPhase::Current,
            Ordering::Greater => StepPhase::Incomplete,
        }
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::List
    }

    fn is_disabled(&self, index: usize) -> bool {
        self.options.is_disabled || self.items.get(index).is_some_and(|item| item.disabled)
    }

    fn reachable_last(&self) -> Option<usize> {
        self.items.len().checked_sub(1).map(|_| self.current())
    }

    fn visual_fill(&self, index: usize, ctx: Ctx) -> Option<[f32; 4]> {
        let emphasized = matches!(self.options.variant, SteplistVariant::Emphasized);
        let hover = self.hovered == Some(index);
        let name = match self.phase(index) {
            StepPhase::Incomplete => return None,
            _ if self.is_disabled(index) => "disabled-background-color",
            StepPhase::Completed => match (emphasized, hover) {
                (true, true) => "accent-background-color-hover",
                (true, false) => "accent-background-color-default",
                (false, true) => "neutral-subdued-background-color-hover",
                (false, false) => "neutral-subdued-background-color-default",
            },
            StepPhase::Current if emphasized => "accent-background-color-default",
            StepPhase::Current => "neutral-background-color-default",
        };
        Some(view::token_color(name, ctx.theme, ctx.scale))
    }

    fn label_color(&self, index: usize, ctx: Ctx) -> [f32; 4] {
        let emphasized = matches!(self.options.variant, SteplistVariant::Emphasized);
        let name = match self.phase(index) {
            _ if self.is_disabled(index) => "disabled-content-color",
            StepPhase::Current if emphasized => "accent-content-color-default",
            StepPhase::Current => "neutral-content-color-default",
            StepPhase::Completed if self.hovered == Some(index) => {
                "neutral-subdued-content-color-hover"
            }
            StepPhase::Completed | StepPhase::Incomplete => "neutral-subdued-content-color-default",
        };
        view::token_color(name, ctx.theme, ctx.scale)
    }

    fn track_color(&self, index: usize, ctx: Ctx) -> [f32; 4] {
        let name = match (self.phase(index), self.options.variant) {
            (StepPhase::Completed, SteplistVariant::Emphasized) => "accent-visual-color",
            (StepPhase::Completed, _) => "neutral-subdued-background-color-default",
            _ => "neutral-visual-color",
        };
        view::token_color(name, ctx.theme, ctx.scale)
    }

    fn visual(&self, index: usize, ctx: Ctx) -> View {
        let side = ctx.size.pick(VISUAL_SIZE);
        let fill = self.visual_fill(index, ctx);
        let label = self.label_color(index, ctx);
        let glyph_color = fill.map_or(label, |_| view::gray(25, ctx.theme, ctx.scale));
        let glyph = (ctx.size != Size::S).then(|| match self.phase(index) {
            StepPhase::Completed => View::icon(IconName::Checkmark, side * 0.6, glyph_color),
            _ => View::text((index + 1).to_string(), side * 0.6, 700.0, glyph_color),
        });
        let base = View::row()
            .size(side, side)
            .radius(side / 2.0)
            .align_center()
            .justify_center();
        let base = match fill {
            Some(color) => base.fill(color),
            None => base.border(
                token_length("border-width-200", ctx.scale, 2.0),
                view::token_color("neutral-visual-color", ctx.theme, ctx.scale),
            ),
        };
        base.with_all(glyph)
    }

    fn track(&self, index: usize, ctx: Ctx) -> View {
        let thickness = token_length("bar-thickness-extra-small", ctx.scale, 2.0);
        let color = self.track_color(index, ctx);
        if ctx.vertical {
            View::boxed()
                .width(thickness)
                .height(ctx.size.pick(STEP_WIDTH))
                .fill(color)
        } else {
            View::boxed().height(thickness).grow(1.0).fill(color)
        }
    }

    fn step(&self, index: usize, item: &StepItem, ctx: Ctx) -> View {
        let is_last = index + 1 == self.items.len();
        let to_track = ctx.size.pick(STEP_TO_TRACK);
        let label_gap = token_length(
            ctx.size.pick([
                "base-gap-small",
                "base-gap-medium",
                "base-gap-large",
                "base-gap-extra-large",
            ]),
            ctx.scale,
            ctx.size.pick([4.0, 6.0, 6.0, 6.0]),
        );
        let label = (!item.label.is_empty()).then(|| {
            View::text(
                item.label.as_str(),
                view::font(ctx.size, ctx.scale),
                400.0,
                self.label_color(index, ctx),
            )
        });
        let track = (!is_last).then(|| self.track(index, ctx));
        let (ring, ring_color) = if self.focused == Some(index) {
            (
                token_length("border-width-200", ctx.scale, 2.0),
                view::token_color("focus-indicator-color", ctx.theme, ctx.scale),
            )
        } else {
            (0.0, view::CLEAR)
        };
        let mark = if ctx.vertical {
            View::column()
        } else {
            View::row()
        }
        .align_center()
        .gap(to_track)
        .with(self.visual(index, ctx))
        .with_all(track);
        let step = if ctx.vertical {
            View::row().gap(label_gap).with(mark).with_all(label)
        } else {
            View::column()
                .gap(label_gap)
                .width(ctx.size.pick(STEP_WIDTH))
                .with_all(label)
                .with(mark)
        };
        step.border(ring, ring_color).radius(4.0)
    }

    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let ctx = Ctx {
            size: Size::from(self.options.size),
            vertical: matches!(self.options.orientation, SteplistOrientation::Vertical),
            theme,
            scale,
        };
        let container = if ctx.vertical {
            View::column()
        } else {
            View::row()
        };
        container.with_all(
            self.items
                .iter()
                .enumerate()
                .map(|(index, item)| self.step(index, item, ctx)),
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SteplistAction {
    Select(usize),
    Advance,
    Back,
    SetHovered(Option<usize>),
    SetFocused(Option<usize>),
    FocusNext,
    FocusPrevious,
    SetDisabled(bool),
}

#[derive(Debug, Default, Clone, Copy)]
pub struct Steplist;

impl Reducer for Steplist {
    type State = SteplistState;
    type Action = SteplistAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        if let SteplistAction::SetDisabled(disabled) = action {
            state.options.is_disabled = disabled;
            if disabled {
                state.hovered = None;
                state.focused = None;
            }
            return Effect::none();
        }
        if state.options.is_disabled {
            return Effect::none();
        }
        let current = state.current();
        let last = state.reachable_last();
        match action {
            SteplistAction::Select(index) if index < current && !state.is_disabled(index) => {
                state.current = index;
            }
            SteplistAction::Select(_) | SteplistAction::SetDisabled(_) => {}
            SteplistAction::Advance => {
                if current + 1 < state.items.len() {
                    state.current = current + 1;
                }
            }
            SteplistAction::Back => state.current = current.saturating_sub(1),
            SteplistAction::SetHovered(index) => {
                state.hovered = index.filter(|&at| at < current && !state.is_disabled(at));
            }
            SteplistAction::SetFocused(index) => {
                state.focused = index.filter(|&at| at <= current && at < state.items.len());
            }
            SteplistAction::FocusNext => {
                state.focused = last.map(|last| state.focused.map_or(0, |at| (at + 1).min(last)));
            }
            SteplistAction::FocusPrevious => {
                state.focused =
                    last.map(|last| state.focused.map_or(last, |at| at.saturating_sub(1)));
            }
        }
        Effect::none()
    }
}

#[cfg(test)]
mod tests;
