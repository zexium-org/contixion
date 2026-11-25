//! `Coachmark` ウィジェット (SDD `coach-mark` 準拠)。操作の手順を 1 段ずつ案内する面。
//!
//! 寸法は `coach-mark-*` (幅、内容までの余白、見出しと本文の文字、ページ表示)。対象を囲む輪は
//! `coach-indicator-*` (外へ広げる量 = 隙間 + 太さ、色、不透明度)。面の位置決めは `place` に任せる。
//! 画像を置く領域 (`coach-mark-media-*`) は持たないため、`show_image` (SDD 4.5 で `hideImage` から改名) は未対応。`actions` は生成されない。

use std::ops::{Deref, DerefMut};

use crate::tokens::{Scale, Theme};
use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_design_data::components::CoachMarkOptions;

use crate::button::{ButtonState, ButtonTreatment, ButtonVariant};
use crate::common::token_length;
use crate::view::{self, View};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CoachmarkState {
    pub options: CoachMarkOptions,
    step: usize,
    total: usize,
    open: bool,
}

impl Deref for CoachmarkState {
    type Target = CoachMarkOptions;
    fn deref(&self) -> &Self::Target {
        &self.options
    }
}

impl DerefMut for CoachmarkState {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.options
    }
}

impl CoachmarkState {
    /// 開いた案内。`total` は 1 以上へ丸める。
    #[must_use]
    pub fn new(title: impl Into<String>, description: impl Into<String>, total: usize) -> Self {
        Self {
            options: CoachMarkOptions {
                title: Some(title.into()),
                description: Some(description.into()),
                ..CoachMarkOptions::default()
            },
            step: 0,
            total: total.max(1),
            open: true,
        }
    }

    /// 0 始まりの現在の段。
    #[must_use]
    pub const fn step(&self) -> usize {
        self.step
    }

    #[must_use]
    pub const fn total(&self) -> usize {
        self.total
    }

    #[must_use]
    pub const fn is_open(&self) -> bool {
        self.open
    }

    #[must_use]
    pub const fn is_last(&self) -> bool {
        self.step + 1 >= self.total
    }

    /// `1 of 3` の形のページ表示。
    #[must_use]
    pub fn page_text(&self) -> String {
        format!("{} of {}", self.step + 1, self.total)
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::Dialog
    }

    /// `target` ([幅, 高さ]) の対象を囲む輪。外へ `隙間 + 太さ` だけ広がる。
    #[must_use]
    pub fn indicator_view(&self, theme: Theme, scale: Scale, target: [f32; 2]) -> View {
        let gap = token_length("coach-indicator-collapsed-gap", scale, 2.0);
        let thickness = token_length("coach-indicator-collapsed-ring-thickness", scale, 4.0);
        let round = token_length(
            "coach-indicator-collapsed-ring-rounding-increment",
            scale,
            6.0,
        );
        let grow = 2.0 * (gap + thickness);
        let base = view::token_color("coach-indicator-color", theme, scale);
        let color = [
            base[0],
            base[1],
            base[2],
            token_length("coach-indicator-opacity", scale, 0.2),
        ];
        View::boxed()
            .size(target[0] + grow, target[1] + grow)
            .radius(round)
            .border(thickness, color)
    }

    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        if !self.open {
            return View::empty();
        }
        let color = view::content_color(theme, scale, false);
        let button = |label: &str, variant, treatment| {
            let mut state = ButtonState::new(label);
            state.variant = variant;
            state.style = treatment;
            state.view(theme, scale)
        };
        let next = if self.is_last() { "Done" } else { "Next" };
        let actions = View::row()
            .gap(8.0)
            .with_all(
                (!self.is_last())
                    .then(|| button("Skip", ButtonVariant::Secondary, ButtonTreatment::Outline)),
            )
            .with(button(next, ButtonVariant::Accent, ButtonTreatment::Fill));
        let footer = View::row()
            .between()
            .align_center()
            .with(View::text(
                self.page_text(),
                token_length("coach-mark-pagination-body-font-size", scale, 14.0),
                400.0,
                view::token_color("coach-mark-pagination-color", theme, scale),
            ))
            .with(actions);
        view::surface(theme, scale)
            .min_width(token_length("coach-mark-minimum-width", scale, 296.0))
            .max_width(token_length("coach-mark-maximum-width", scale, 380.0))
            .pad_all(token_length("coach-mark-edge-to-content", scale, 24.0))
            .gap(12.0)
            .stretch()
            .with(View::text(
                self.title.as_deref().unwrap_or_default(),
                token_length("coach-mark-title-font-size", scale, 16.0),
                700.0,
                color,
            ))
            .with(View::text(
                self.description.as_deref().unwrap_or_default(),
                token_length("coach-mark-body-font-size", scale, 16.0),
                400.0,
                color,
            ))
            .with(footer)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CoachmarkAction {
    /// 開いているとき、次の段へ進む。最後の段では閉じる。
    Next,
    /// 開いているとき、前の段へ戻る。先頭で止まる。
    Previous,
    /// 先頭の段から開き直す。
    Open,
    /// 閉じる (省略または完了)。
    Close,
}

#[derive(Debug, Default, Clone, Copy)]
pub struct Coachmark;

impl Reducer for Coachmark {
    type State = CoachmarkState;
    type Action = CoachmarkAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            CoachmarkAction::Open => (state.open, state.step) = (true, 0),
            CoachmarkAction::Close => state.open = false,
            _ if !state.open => {}
            CoachmarkAction::Next if state.is_last() => state.open = false,
            CoachmarkAction::Next => state.step += 1,
            CoachmarkAction::Previous => state.step = state.step.saturating_sub(1),
        }
        Effect::none()
    }
}
