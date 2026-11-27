//! `Steplist` ウィジェット (SDD `steplist` 準拠)。一連の手順の進み具合を、完了・現在・未完了で示す。
//!
//! 各手順の状態は現在位置 (`current`) から決まる: 手前は完了、一致は現在、後ろは未完了 (線形の流れ)。
//! SDD の `items[].stepState` と `currentStep` はこの導出で置き換える。選べるのは完了した手順だけで、
//! 選ぶとそこが現在になる。焦点は到達できる手順 (`0..=current`) の間だけ動き、端で止まる。
//! 無効のとき `SetDisabled` 以外は無視する。大きさ S は数字と記号を描かない (SDD の指針)。
//!
//! 寸法 `steplist-*` は dataset の `tokens/` に行がなく (S15)、`platform.tokens.json` で宣言した値を定数に持つ。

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

/// `steplist-visual-size-{small,medium,large,extra-large}` (px)。
const VISUAL_SIZE: [f32; 4] = [8.0, 16.0, 24.0, 32.0];
/// `steplist-step-default-width-{small,medium,large,extra-large}` (px)。
const STEP_WIDTH: [f32; 4] = [46.0, 54.0, 70.0, 78.0];
/// `steplist-step-to-track-size-{small,medium,large,extra-large}` (px)。
const STEP_TO_TRACK: [f32; 4] = [6.0, 7.0, 8.0, 9.0];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StepItem {
    pub label: String,
    pub disabled: bool,
}

/// 手順の進み具合。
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

/// 描画の共通入力。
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

    /// 現在位置。手順の数を超える値は最後の手順へ寄せる。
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

    /// 現在位置 (手順がなければ 0)。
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

    /// 焦点が届く最後の手順。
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

    /// 手順の後ろへ伸びる線の色 (完了した手順の線だけが進んだ色)。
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
    /// 完了した手順だけ選べる。選ぶとそこが現在になる。
    Select(usize),
    /// 現在を 1 つ進める (最後で止まる)。
    Advance,
    /// 現在を 1 つ戻す (最初で止まる)。
    Back,
    /// 完了した手順だけホバーを受ける。範囲外と他は `None` にする。
    SetHovered(Option<usize>),
    /// 到達できない手順は `None` にする。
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
mod tests {
    use super::*;

    fn three() -> SteplistState {
        SteplistState::new()
            .with_step("a")
            .with_step("b")
            .with_step("c")
            .with_current(1)
    }

    /// `platform.tokens.json` の `legacyKey` の項目の `value` (px)。
    fn platform_px(legacy_key: &str) -> Option<f32> {
        let text = include_str!("../../../platform/extensions/tokens/platform.tokens.json");
        let needle = format!("\"legacyKey\": \"{legacy_key}\"");
        let (_, rest) = text.split_once(&needle)?;
        let (_, after_val) = rest.split_once("\"value\": \"")?;
        let (val_str, _) = after_val.split_once('"')?;
        val_str.strip_suffix("px")?.parse().ok()
    }

    #[test]
    fn dimensions_equal_the_platform_tokens() {
        for (index, step) in ["small", "medium", "large", "extra-large"]
            .iter()
            .enumerate()
        {
            let at = |table: [f32; 4]| table.get(index).copied();
            assert_eq!(
                platform_px(&format!("steplist-visual-size-{step}")),
                at(VISUAL_SIZE)
            );
            assert_eq!(
                platform_px(&format!("steplist-step-default-width-{step}")),
                at(STEP_WIDTH)
            );
            assert_eq!(
                platform_px(&format!("steplist-step-to-track-size-{step}")),
                at(STEP_TO_TRACK)
            );
        }
    }

    #[test]
    fn phases_follow_the_current_position() {
        let state = three();
        assert_eq!(
            [state.phase(0), state.phase(1), state.phase(2)],
            [
                StepPhase::Completed,
                StepPhase::Current,
                StepPhase::Incomplete
            ]
        );
    }

    #[test]
    fn current_is_clamped_to_the_last_step() {
        assert_eq!(three().with_current(99).current(), 2);
        assert_eq!(SteplistState::new().with_current(5).current(), 0);
    }

    #[test]
    fn only_completed_steps_are_selectable() {
        let mut state = three();
        Steplist.reduce(&mut state, SteplistAction::Select(2));
        assert_eq!(state.current(), 1);
        Steplist.reduce(&mut state, SteplistAction::Select(0));
        assert_eq!(state.current(), 0);
    }

    #[test]
    fn advance_and_back_stop_at_the_ends() {
        let mut state = three();
        Steplist.reduce(&mut state, SteplistAction::Advance);
        Steplist.reduce(&mut state, SteplistAction::Advance);
        assert_eq!(state.current(), 2);
        for _ in 0..3 {
            Steplist.reduce(&mut state, SteplistAction::Back);
        }
        assert_eq!(state.current(), 0);
    }

    #[test]
    fn focus_stays_within_reachable_steps() {
        let mut state = three();
        Steplist.reduce(&mut state, SteplistAction::SetFocused(Some(2)));
        assert_eq!(state.focused(), None);
        for _ in 0..4 {
            Steplist.reduce(&mut state, SteplistAction::FocusNext);
        }
        assert_eq!(state.focused(), Some(1));
        Steplist.reduce(&mut state, SteplistAction::FocusPrevious);
        Steplist.reduce(&mut state, SteplistAction::FocusPrevious);
        assert_eq!(state.focused(), Some(0));
    }

    #[test]
    fn hover_is_limited_to_completed_steps() {
        let mut state = three();
        Steplist.reduce(&mut state, SteplistAction::SetHovered(Some(1)));
        assert_eq!(state.hovered, None);
        Steplist.reduce(&mut state, SteplistAction::SetHovered(Some(0)));
        assert_eq!(state.hovered, Some(0));
    }

    #[test]
    fn disabled_ignores_everything_but_enable() {
        let mut state = three();
        Steplist.reduce(&mut state, SteplistAction::SetDisabled(true));
        Steplist.reduce(&mut state, SteplistAction::Select(0));
        Steplist.reduce(&mut state, SteplistAction::Advance);
        assert_eq!(state.current(), 1);
        Steplist.reduce(&mut state, SteplistAction::SetDisabled(false));
        Steplist.reduce(&mut state, SteplistAction::Advance);
        assert_eq!(state.current(), 2);
    }

    #[test]
    fn last_step_has_no_track() {
        let count = |steps: usize| {
            (0..steps)
                .fold(SteplistState::new(), |state, _| state.with_step(""))
                .view(Theme::Light, Scale::Desktop)
                .node_count()
        };
        // 1 手順は step・row・visual・記号の 4 node。手順を足すと、その 4 node と前の手順の線 1 node が増える。
        assert_eq!(count(2) - count(1), 5);
    }

    #[test]
    fn small_size_draws_no_glyph() {
        let medium = three().view(Theme::Light, Scale::Desktop).node_count();
        let small = three()
            .with_size(Size::S)
            .view(Theme::Light, Scale::Desktop)
            .node_count();
        assert!(small < medium);
    }
}
