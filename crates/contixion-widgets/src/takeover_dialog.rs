//! `TakeoverDialogState` ウィジェット (SDD `takeover-dialog` 準拠)。複雑な作業を載せる大きなダイアログ。
//!
//! `variant`: `dialog` は画面の四辺に `container-padding-3x-large` の余白を残し、`corner-radius-800` で角を丸め、
//! 背面に `overlay-color` を `overlay-opacity` の不透明度で塗る。`full screen` は余白・角丸・覆いを持たず画面を満たす。
//! 容器の背景は `background-layer-2-color`。ボタンは取り消し、副操作、確認の順に右へ寄せる。
//! SDD に寸法の宣言がない見出しは `HeadingSize::M`、容器の余白は `spacing-400`、要素の間隔は `spacing-300` とする。
//! `header-content` は見出しの右、`body` は見出しの下に置く。

use std::ops::Deref;

use accesskit::Role;
use contixion_core::{Effect, Reducer};
pub use contixion_design_data::components::TakeoverDialogVariant;
use contixion_design_data::components::{TakeoverDialogOptions, TakeoverDialogPart};

use crate::button::{ButtonState, ButtonTreatment, ButtonVariant};
use crate::button_group::ButtonGroupState;
use crate::common::{Size, resolve_length_or, token_length};
use crate::heading::{HeadingSize, HeadingState};
use crate::tokens::{Scale, Theme, token_by_name};
use crate::view::{self, View};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TakeoverDialogState {
    options: TakeoverDialogOptions,
    /// 取り消しボタンを出すか。SDD の `cancelActionLabel` は「未定義なら非表示」だが、生成型は
    /// 既定値を持つ `String` で未定義を表せないため、表示の有無だけをここに持つ。
    has_cancel: bool,
    open: bool,
}

impl Deref for TakeoverDialogState {
    type Target = TakeoverDialogOptions;

    fn deref(&self) -> &Self::Target {
        &self.options
    }
}

fn dialog_button(label: &str, variant: ButtonVariant, treatment: ButtonTreatment) -> ButtonState {
    let mut button = ButtonState::new(label);
    button.options.variant = variant;
    button.options.style = treatment;
    button
}

fn outline_button(label: &str) -> ButtonState {
    dialog_button(label, ButtonVariant::Secondary, ButtonTreatment::Outline)
}

impl TakeoverDialogState {
    /// 開いた状態の `dialog` 変種。
    #[must_use]
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            options: TakeoverDialogOptions {
                title: Some(title.into()),
                ..TakeoverDialogOptions::default()
            },
            has_cancel: false,
            open: true,
        }
    }

    #[must_use]
    pub const fn with_variant(mut self, variant: TakeoverDialogVariant) -> Self {
        self.options.variant = variant;
        self
    }

    #[must_use]
    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.options.description = Some(description.into());
        self
    }

    #[must_use]
    pub fn with_primary(mut self, label: impl Into<String>) -> Self {
        self.options.primary_action_label = Some(label.into());
        self
    }

    #[must_use]
    pub fn with_secondary(mut self, label: impl Into<String>) -> Self {
        self.options.secondary_action_label = Some(label.into());
        self
    }

    #[must_use]
    pub fn with_cancel(mut self, label: impl Into<String>) -> Self {
        self.options.cancel_action_label = label.into();
        self.has_cancel = true;
        self
    }

    #[must_use]
    pub const fn with_open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    #[must_use]
    pub const fn is_open(&self) -> bool {
        self.open
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::Dialog
    }

    /// 容器の矩形 `[x, y, 幅, 高さ]`。`viewport` は `[幅, 高さ]`。
    fn container_rect(&self, scale: Scale, viewport: [f32; 2]) -> [f32; 4] {
        let [width, height] = viewport;
        match self.options.variant {
            TakeoverDialogVariant::Dialog => {
                let margin = token_length("container-padding-3x-large", scale, 40.0)
                    .min(width.min(height) / 2.0);
                [
                    margin,
                    margin,
                    margin.mul_add(-2.0, width),
                    margin.mul_add(-2.0, height),
                ]
            }
            TakeoverDialogVariant::FullScreen => [0.0, 0.0, width, height],
        }
    }

    /// 背面の覆い。`full screen` は持たない。
    fn overlay(&self, theme: Theme, scale: Scale, viewport: [f32; 2]) -> Option<View> {
        matches!(self.options.variant, TakeoverDialogVariant::Dialog).then(|| {
            let [red, green, blue, _] = view::token_color("overlay-color", theme, scale);
            let opacity = resolve_length_or(token_by_name("overlay-opacity"), theme, scale, 0.4);
            View::boxed()
                .target(TakeoverDialogPart::Overlay as u32)
                .size(viewport[0], viewport[1])
                .fill([red, green, blue, opacity])
        })
    }

    fn buttons(&self, theme: Theme, scale: Scale) -> View {
        let mut group = ButtonGroupState::new();
        group.items =
            self.has_cancel
                .then(|| outline_button(&self.options.cancel_action_label))
                .into_iter()
                .chain(self.secondary_action_label.as_deref().map(outline_button))
                .chain(self.primary_action_label.as_deref().map(|label| {
                    dialog_button(label, ButtonVariant::Accent, ButtonTreatment::Fill)
                }))
                .collect();
        View::row()
            .target(TakeoverDialogPart::ButtonGroup as u32)
            .justify_end()
            .with(group.view(theme, scale))
    }

    /// 覆いと容器。`header_content` は見出しの右、`body` は見出しの下に置く。閉じていれば空。
    #[must_use]
    pub fn view_with(
        &self,
        theme: Theme,
        scale: Scale,
        viewport: [f32; 2],
        header_content: Option<View>,
        body: Vec<View>,
    ) -> View {
        if !self.open {
            return View::empty();
        }
        let [x, y, width, height] = self.container_rect(scale, viewport);
        let padding = token_length("spacing-400", scale, 24.0);
        let gap = token_length("spacing-300", scale, 16.0);
        let content_color = view::content_color(theme, scale, false);
        let radius = match self.options.variant {
            TakeoverDialogVariant::Dialog => token_length("corner-radius-800", scale, 16.0),
            TakeoverDialogVariant::FullScreen => 0.0,
        };
        let title = HeadingState::new(self.title.as_deref().unwrap_or_default())
            .with_size(HeadingSize::M)
            .view(theme, scale)
            .target(TakeoverDialogPart::Title as u32);
        let header = View::row()
            .gap(gap)
            .align_center()
            .between()
            .with(title)
            .with_all(header_content.map(|content| {
                View::row()
                    .target(TakeoverDialogPart::HeaderContent as u32)
                    .with(content)
            }));
        let body = View::column()
            .target(TakeoverDialogPart::Body as u32)
            .grow(1.0)
            .gap(gap)
            .with_all(self.description.as_ref().map(|description| {
                View::text(
                    description,
                    view::font(Size::M, scale),
                    400.0,
                    content_color,
                )
            }))
            .with_all(body);
        let container = View::column()
            .target(TakeoverDialogPart::Container as u32)
            .size(width, height)
            .at(x, y)
            .pad_all(padding)
            .gap(gap)
            .stretch()
            .radius(radius)
            .fill(view::token_color("background-layer-2-color", theme, scale))
            .with(header)
            .with(body)
            .with(self.buttons(theme, scale));
        View::boxed()
            .size(viewport[0], viewport[1])
            .with_all(self.overlay(theme, scale, viewport))
            .with(container)
    }

    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale, viewport: [f32; 2]) -> View {
        self.view_with(theme, scale, viewport, None, Vec::new())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TakeoverDialogAction {
    Open,
    /// 確認。閉じる。
    Confirm,
    /// 副操作。ラベルがあるときだけ閉じる。
    Secondary,
    /// 取り消し。ラベルがあるときだけ閉じる。
    Cancel,
    /// SDD の `dismiss` intent (Escape)。閉じる。
    Dismiss,
}

#[derive(Debug, Default, Clone, Copy)]
pub struct TakeoverDialog;

impl Reducer for TakeoverDialog {
    type State = TakeoverDialogState;
    type Action = TakeoverDialogAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            TakeoverDialogAction::Open => state.open = true,
            TakeoverDialogAction::Confirm | TakeoverDialogAction::Dismiss => state.open = false,
            TakeoverDialogAction::Secondary if state.secondary_action_label.is_some() => {
                state.open = false;
            }
            TakeoverDialogAction::Cancel if state.has_cancel => state.open = false,
            TakeoverDialogAction::Secondary | TakeoverDialogAction::Cancel => {}
        }
        Effect::none()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const VIEWPORT: [f32; 2] = [640.0, 400.0];

    fn reduced(state: &mut TakeoverDialogState, action: TakeoverDialogAction) -> bool {
        let _ = TakeoverDialog.reduce(state, action);
        state.is_open()
    }

    #[test]
    fn confirm_and_dismiss_close_then_open_reopens() {
        for action in [TakeoverDialogAction::Confirm, TakeoverDialogAction::Dismiss] {
            let mut state = TakeoverDialogState::new("t");
            assert!(!reduced(&mut state, action));
            assert!(reduced(&mut state, TakeoverDialogAction::Open));
        }
    }

    #[test]
    fn secondary_closes_only_with_label() {
        let mut without = TakeoverDialogState::new("t");
        assert!(reduced(&mut without, TakeoverDialogAction::Secondary));
        let mut with = TakeoverDialogState::new("t").with_secondary("s");
        assert!(!reduced(&mut with, TakeoverDialogAction::Secondary));
    }

    #[test]
    fn cancel_closes_only_with_label() {
        let mut without = TakeoverDialogState::new("t");
        assert!(reduced(&mut without, TakeoverDialogAction::Cancel));
        let mut with = TakeoverDialogState::new("t").with_cancel("c");
        assert!(!reduced(&mut with, TakeoverDialogAction::Cancel));
    }

    #[test]
    fn closed_draws_nothing() {
        let closed = TakeoverDialogState::new("t").with_open(false);
        assert_eq!(
            closed
                .view(Theme::Light, Scale::Desktop, VIEWPORT)
                .node_count(),
            View::empty().node_count()
        );
    }

    #[test]
    fn only_dialog_variant_draws_overlay() {
        let dialog = TakeoverDialogState::new("t").view(Theme::Light, Scale::Desktop, VIEWPORT);
        let full = TakeoverDialogState::new("t")
            .with_variant(TakeoverDialogVariant::FullScreen)
            .view(Theme::Light, Scale::Desktop, VIEWPORT);
        assert_eq!(dialog.node_count(), full.node_count() + 1);
    }

    #[test]
    fn full_screen_fills_viewport_and_dialog_keeps_margin() {
        let full = TakeoverDialogState::new("t").with_variant(TakeoverDialogVariant::FullScreen);
        assert_eq!(
            full.container_rect(Scale::Desktop, VIEWPORT),
            [0.0, 0.0, VIEWPORT[0], VIEWPORT[1]]
        );
        let [x, y, width, height] =
            TakeoverDialogState::new("t").container_rect(Scale::Desktop, VIEWPORT);
        assert!(x > 0.0);
        assert!((x - y).abs() < f32::EPSILON);
        assert!((x.mul_add(2.0, width) - VIEWPORT[0]).abs() < 1e-3);
        assert!((y.mul_add(2.0, height) - VIEWPORT[1]).abs() < 1e-3);
    }

    #[test]
    fn header_content_and_description_add_nodes() {
        let state = TakeoverDialogState::new("t");
        let plain = state
            .view(Theme::Light, Scale::Desktop, VIEWPORT)
            .node_count();
        let with = state
            .view_with(
                Theme::Light,
                Scale::Desktop,
                VIEWPORT,
                Some(View::boxed().size(10.0, 10.0)),
                Vec::new(),
            )
            .node_count();
        assert_eq!(with, plain + 2);
    }
}
