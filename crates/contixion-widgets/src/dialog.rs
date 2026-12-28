//! Dialog ウィジェット (SDD `standard-dialog` 準拠)。
//!
//! `show_image` が真のとき `cover-image` を最上部に置き、上余白を 0 にする (visuals の
//! `paddingBlockStart`)。画像は `view_with_cover_image` で渡す。渡さなければ高さ 140 の
//! 代替面を描く。横方向は全幅 (`fullBleed`): 左右の負の余白で容器の余白を相殺し、
//! 枠の内側いっぱいまで広げる。上隅の角丸は容器と同じ 16。
//! `description`・`footer`・操作ラベルは描かない。

use std::ops::{Deref, DerefMut};
use std::time::Duration;

use crate::tokens::{Scale, Theme, TokenName};
use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_design_data::components::{StandardDialogOptions, StandardDialogPart};
use contixion_icons::IconName;
use contixion_widgets_core::{MotionPreference, Presence};

use crate::common::{resolve_color_or, resolve_length_or};

#[derive(Debug, Clone, PartialEq)]
pub struct DialogState {
    pub options: StandardDialogOptions,
    /// 論理的な開閉。即時に切り替わり、`aria` 等はこちらを反映する。
    pub open: bool,
    pub dismissable: bool,
    /// 表示の存在遷移。退場の完了まで面を残す。
    presence: Presence,
}

impl Default for DialogState {
    fn default() -> Self {
        Self {
            options: StandardDialogOptions::default(),
            open: true,
            dismissable: true,
            presence: Presence::open(),
        }
    }
}

impl Deref for DialogState {
    type Target = StandardDialogOptions;
    fn deref(&self) -> &Self::Target {
        &self.options
    }
}

impl DerefMut for DialogState {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.options
    }
}

impl DialogState {
    #[must_use]
    pub fn new(headline: impl Into<String>) -> Self {
        Self {
            options: StandardDialogOptions {
                title: Some(headline.into()),
                ..StandardDialogOptions::default()
            },
            ..Self::default()
        }
    }

    /// `cover-image` を出すか。画像そのものは `view_with_cover_image` で渡す。
    #[must_use]
    pub const fn with_show_image(mut self, show_image: bool) -> Self {
        self.options.show_image = show_image;
        self
    }

    /// モーション設定を与える。縮小設定では開閉が即時になる。
    #[must_use]
    pub fn with_motion_preference(mut self, preference: MotionPreference) -> Self {
        self.presence.set_preference(preference);
        self
    }

    pub fn set_motion_preference(&mut self, preference: MotionPreference) {
        self.presence.set_preference(preference);
    }

    #[must_use]
    pub const fn motion_preference(&self) -> MotionPreference {
        self.presence.preference()
    }

    /// 論理的に開いているか。
    #[must_use]
    pub const fn is_open(&self) -> bool {
        self.open
    }

    /// 面を描くべきか。退場の完了までは真。
    #[must_use]
    pub fn is_present(&self) -> bool {
        self.presence.is_present_for(self.open)
    }

    /// 表示の進行率 `0.0..=1.0`。
    #[must_use]
    pub fn presence_value(&self) -> f32 {
        self.presence.effective_value(self.open)
    }

    /// 開閉の遷移中か。
    #[must_use]
    pub fn animating(&self) -> bool {
        self.presence.is_animating()
    }

    /// 時間を進める。まだ遷移中なら真を返す。
    pub fn tick(&mut self, dt: Duration) -> bool {
        self.presence.advance(dt)
    }

    /// 開閉を切り替える。論理開閉は即時、表示は遷移する。
    pub fn set_open(&mut self, open: bool) {
        self.open = open;
        self.presence.set_open(open);
    }

    #[must_use]
    pub fn min_width(&self, scale: Scale) -> f32 {
        resolve_length_or(
            Some(TokenName::AlertDialogMinimumWidth),
            Theme::Light,
            scale,
            288.0,
        )
    }

    #[must_use]
    pub fn max_width(&self, scale: Scale) -> f32 {
        resolve_length_or(
            Some(TokenName::AlertDialogMaximumWidth),
            Theme::Light,
            scale,
            480.0,
        )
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
        Role::Dialog
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DialogAction {
    Dismiss,
    Open,
    /// 経過時間を進める。ホストのフレーム周期で送る。
    Tick(Duration),
}

#[derive(Debug, Default, Clone, Copy)]
pub struct Dialog;

impl Reducer for Dialog {
    type State = DialogState;
    type Action = DialogAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            DialogAction::Dismiss => {
                if state.dismissable {
                    state.set_open(false);
                }
            }
            DialogAction::Open => {
                state.set_open(true);
            }
            DialogAction::Tick(dt) => {
                state.tick(dt);
            }
        }
        Effect::none()
    }
}

use crate::view::{self, View};

impl DialogState {
    /// 中身だけを置く。`show_image` が真なら代替面の `cover-image` を描く。
    #[must_use]
    pub fn view_with(&self, theme: Theme, scale: Scale, content: Vec<View>) -> View {
        self.render(theme, scale, None, content)
    }

    /// `cover` を `cover-image` として置く。表示は `show_image` が決めるため、
    /// `with_show_image(true)` と併せて使う。真でなければ `cover` は描かない。
    #[must_use]
    pub fn view_with_cover_image(
        &self,
        theme: Theme,
        scale: Scale,
        cover: View,
        content: Vec<View>,
    ) -> View {
        self.render(theme, scale, Some(cover), content)
    }

    fn render(&self, theme: Theme, scale: Scale, cover: Option<View>, content: Vec<View>) -> View {
        if !self.is_present() {
            return View::empty();
        }
        let presence = self.presence_value();
        let fs = view::font(crate::common::Size::L, scale);
        let color = self.content_color(theme, scale);
        let mut head = View::row()
            .between()
            .align_center()
            .target(StandardDialogPart::Header as u32)
            .with(
                View::text(
                    self.title.as_deref().unwrap_or_default(),
                    fs * 1.25,
                    700.0,
                    color,
                )
                .target(StandardDialogPart::Title as u32),
            );
        if self.dismissable {
            head = head.with(
                View::icon(IconName::Close, fs * 1.2, color)
                    .target(StandardDialogPart::CloseButton as u32),
            );
        }
        // `cover-image` の高さは visuals の 140。画像がなければ代替面。
        // `fullBleed`: 負の余白はレイアウトが受け付けないため、容器の余白を
        // 0 にして帯を枠いっぱいに広げ、中身側の列に 24 の余白を持たせる。
        let cover_image = self.options.show_image.then(|| {
            let mut band = View::row()
                .height(140.0)
                .radii([16.0, 16.0, 0.0, 0.0])
                .target(StandardDialogPart::CoverImage as u32);
            band = match cover {
                Some(image) => band.with(image.height(140.0).grow(1.0)),
                None => band.fill(view::gray(200, theme, scale)),
            };
            band
        });
        let inner = View::column()
            .pad(24.0, 16.0, 24.0, 24.0)
            .gap(16.0)
            .stretch()
            .with(head)
            .with(
                View::boxed()
                    .height(1.0)
                    .fill(view::gray(200, theme, scale)),
            )
            .with_all(content);
        view::surface(theme, scale)
            .at(0.0, (1.0 - presence) * 8.0)
            .opacity(presence)
            .min_width(self.min_width(scale))
            .max_width(self.max_width(scale))
            .stretch()
            .radius(16.0)
            .target(StandardDialogPart::Container as u32)
            .with_all(cover_image)
            .with(inner)
    }

    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        self.view_with(theme, scale, Vec::new())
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
    fn cover_image_shown_only_with_show_image() {
        let cover = || View::boxed().size(320.0, 140.0);
        let hidden = DialogState::new("title").view_with_cover_image(
            Theme::Light,
            Scale::Desktop,
            cover(),
            Vec::new(),
        );
        let mut found = Vec::new();
        targets(&hidden, &mut found);
        assert!(!found.contains(&(StandardDialogPart::CoverImage as u32)));
        assert!(hidden.layout.padding.iter().all(|p| p.abs() < 0.01));

        let shown = DialogState::new("title")
            .with_show_image(true)
            .view_with_cover_image(Theme::Light, Scale::Desktop, cover(), Vec::new());
        let mut found = Vec::new();
        targets(&shown, &mut found);
        assert!(found.contains(&(StandardDialogPart::CoverImage as u32)));
        // 容器の余白は 0 (`fullBleed`)、中身の列が 24 の余白を持つ。
        assert!(shown.layout.padding.iter().all(|p| p.abs() < 0.01));
        let band = &shown.children[0];
        assert_eq!(band.layout.margin, [0.0, 0.0, 0.0, 0.0]);
        assert_eq!(shown.children[1].layout.padding, [24.0, 16.0, 24.0, 24.0]);
        assert_eq!(band.paint.corner_radius, [16.0, 16.0, 0.0, 0.0]);
        assert!((band.layout.size[1] - 140.0).abs() < 0.01);
    }

    #[test]
    fn show_image_without_image_draws_placeholder() {
        let state = DialogState::new("title").with_show_image(true);
        let view = state.view(Theme::Light, Scale::Desktop);
        let mut found = Vec::new();
        targets(&view, &mut found);
        assert!(found.contains(&(StandardDialogPart::CoverImage as u32)));
        assert!(view.layout.padding[1].abs() < 0.01);
        // 既定では出さない。
        let plain = DialogState::new("title").view(Theme::Light, Scale::Desktop);
        let mut found = Vec::new();
        targets(&plain, &mut found);
        assert!(!found.contains(&(StandardDialogPart::CoverImage as u32)));
        assert!(view.node_count() > plain.node_count());
    }
    #[test]
    fn presence_enters_and_exits() {
        let mut dialog = Dialog;
        let mut state = DialogState::new("title");
        dialog.reduce(&mut state, DialogAction::Dismiss);
        assert!(!state.is_open() && state.is_present() && state.animating());
        // 退場中も面は残り、半透明になる。
        dialog.reduce(
            &mut state,
            DialogAction::Tick(std::time::Duration::from_millis(75)),
        );
        let mid = state.view(Theme::Light, Scale::Desktop);
        assert!(mid.node_count() > 1);
        assert!(state.presence_value() > 0.0 && state.presence_value() < 1.0);
        assert!(mid.paint.fill[3] < 1.0);
        dialog.reduce(
            &mut state,
            DialogAction::Tick(std::time::Duration::from_millis(500)),
        );
        assert!(!state.is_present());
        assert_eq!(state.view(Theme::Light, Scale::Desktop).node_count(), 1);
        // 再び開くと入場し、完了で不透明に戻る。
        dialog.reduce(&mut state, DialogAction::Open);
        assert!(state.is_open() && state.is_present());
        dialog.reduce(
            &mut state,
            DialogAction::Tick(std::time::Duration::from_millis(500)),
        );
        assert_eq!(state.presence_value(), 1.0);
        assert!(!state.animating());
    }
}
