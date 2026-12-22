//! `Coachmark` ウィジェット (SDD `coach-mark` 準拠)。操作の手順を 1 段ずつ案内する面。
//!
//! 寸法は `coach-mark-*` (幅、内容までの余白、見出しと本文の文字、ページ表示)。対象を囲む輪は
//! `coach-indicator-*` (外へ広げる量 = 隙間 + 太さ、色、不透明度)。面の位置決めは `place` に任せる。
//! `show_image` (既定で真) のとき最上部に `cover-image` を置く (visuals の `fullBleed`:
//! 左右の負の余白で容器の余白を相殺し、上余白を 0 にする)。画像は
//! `view_with_cover_image` で渡し、渡さなければ代替面を描く。高さは
//! `coach-mark-media-minimum-height`。`actions` は生成されない。
//!
//! 上部の action-button (`action_label`) はメニューを開閉する (`is_menu_open` が `aria-expanded`、
//! ボタンは `aria-haspopup="menu"`)。開いている間は `menu_items` のメニューを組む。案内が閉じると
//! メニューも閉じる。

use std::ops::{Deref, DerefMut};

use crate::tokens::{Scale, Theme};
use accesskit::{HasPopup, Node as AccessNode, NodeId as AccessNodeId, Role};
use contixion_core::{Effect, Reducer};
use contixion_design_data::components::{CoachMarkOptions, CoachMarkPart};

use crate::button::{ButtonState, ButtonTreatment, ButtonVariant};
use crate::common::token_length;
use crate::menu::{MenuItemData, MenuState};
use crate::view::{self, View};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CoachmarkState {
    pub options: CoachMarkOptions,
    step: usize,
    total: usize,
    open: bool,
    is_menu_open: bool,
    /// 上部の action-button の文言。`None` なら描かない。
    pub action_label: Option<String>,
    /// action-button のメニューの項目。
    pub menu_items: Vec<String>,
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
            is_menu_open: false,
            action_label: None,
            menu_items: Vec::new(),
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

    /// `cover-image` を出すか (既定で真)。画像そのものは `view_with_cover_image` で渡す。
    #[must_use]
    pub const fn with_show_image(mut self, show_image: bool) -> Self {
        self.options.show_image = show_image;
        self
    }

    #[must_use]
    pub fn with_action_label(mut self, label: impl Into<String>) -> Self {
        self.action_label = Some(label.into());
        self
    }

    #[must_use]
    pub fn with_menu_item(mut self, label: impl Into<String>) -> Self {
        self.menu_items.push(label.into());
        self
    }

    /// action-button のメニューが開いているか。
    #[must_use]
    pub const fn is_menu_open(&self) -> bool {
        self.is_menu_open
    }

    /// action-button の `aria-expanded` に対応する開閉状態。
    #[must_use]
    pub const fn aria_expanded(&self) -> bool {
        self.is_menu_open
    }

    /// action-button の `aria-haspopup`。
    #[must_use]
    pub const fn aria_haspopup(&self) -> &'static str {
        "menu"
    }

    /// action-button の役割。
    #[must_use]
    pub const fn action_button_role(&self) -> Role {
        Role::Button
    }

    #[must_use]
    pub const fn action_button_aria(&self) -> crate::view::Aria {
        crate::view::Aria::new(Role::Button)
            .expanded(self.aria_expanded())
            .has_popup(HasPopup::Menu)
    }

    #[must_use]
    pub fn action_button_accesskit_node(&self, popup: Option<AccessNodeId>) -> AccessNode {
        self.action_button_aria().accesskit_node(popup)
    }

    /// action-button のメニュー (SDD の `menu` 合成)。
    #[must_use]
    pub fn menu(&self) -> MenuState {
        let mut menu = MenuState::new();
        menu.items = self
            .menu_items
            .iter()
            .cloned()
            .map(MenuItemData::new)
            .collect();
        menu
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

    /// 中身だけを置く。`show_image` が真なら代替面の `cover-image` を描く。
    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        self.render(theme, scale, None)
    }

    /// `cover` を `cover-image` として置く。表示は `show_image` が決めるため、
    /// 真でなければ `cover` は描かない。
    #[must_use]
    pub fn view_with_cover_image(&self, theme: Theme, scale: Scale, cover: View) -> View {
        self.render(theme, scale, Some(cover))
    }

    fn render(&self, theme: Theme, scale: Scale, cover: Option<View>) -> View {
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
        let edge = token_length("coach-mark-edge-to-content", scale, 24.0);
        let base = view::surface(theme, scale);
        let radius = base.paint.corner_radius[0];
        // `cover-image` (visuals: `fullBleed`、上余白 0、上隅は容器の角丸)。
        let cover_image = self.options.show_image.then(|| {
            let height = token_length("coach-mark-media-minimum-height", scale, 140.0);
            let mut band = View::row()
                .height(height)
                .radii([radius, radius, 0.0, 0.0])
                .target(CoachMarkPart::CoverImage as u32);
            band = match cover {
                Some(image) => band.with(image.height(height).grow(1.0)),
                None => band.fill(view::gray(200, theme, scale)),
            };
            band
        });
        // 負の余白は使えないため容器は余白なし、中身の列に余白を持たせる。
        let inner = View::column()
            .pad(edge, 12.0, edge, edge)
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
            .with(footer);
        let surface = base
            .min_width(token_length("coach-mark-minimum-width", scale, 296.0))
            .max_width(token_length("coach-mark-maximum-width", scale, 380.0))
            .stretch()
            .target(CoachMarkPart::Container as u32)
            .with_all(cover_image)
            .with(inner);
        let Some(label) = &self.action_label else {
            return surface;
        };
        // action-button を面の上、開いているメニューをその下に組む。浮かせる配置はホストの層が行う。
        let mut column = View::column().gap(4.0).with(
            View::row().justify_end().with(
                button(label, ButtonVariant::Secondary, ButtonTreatment::Outline)
                    .aria(self.action_button_aria()),
            ),
        );
        if self.is_menu_open && !self.menu_items.is_empty() {
            column = column.with(self.menu().view(theme, scale));
        }
        column.with(surface)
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
    /// action-button の押下。開いているときだけメニューを開閉する。
    ToggleMenu,
    /// メニューを閉じる要求 (SDD `dismiss` / `menu.dismiss`)。案内自体は閉じない。
    DismissMenu,
}

#[derive(Debug, Default, Clone, Copy)]
pub struct Coachmark;

impl Reducer for Coachmark {
    type State = CoachmarkState;
    type Action = CoachmarkAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            CoachmarkAction::Open => {
                (state.open, state.step, state.is_menu_open) = (true, 0, false);
            }
            CoachmarkAction::Close => (state.open, state.is_menu_open) = (false, false),
            _ if !state.open => {}
            CoachmarkAction::ToggleMenu => state.is_menu_open = !state.is_menu_open,
            CoachmarkAction::DismissMenu => state.is_menu_open = false,
            CoachmarkAction::Next if state.is_last() => {
                (state.open, state.is_menu_open) = (false, false);
            }
            CoachmarkAction::Next => state.step += 1,
            CoachmarkAction::Previous => state.step = state.step.saturating_sub(1),
        }
        Effect::none()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn act(state: &mut CoachmarkState, action: CoachmarkAction) {
        let _ = Coachmark.reduce(state, action);
    }

    #[test]
    fn menu_toggles_and_dismisses_without_closing() {
        let mut state = CoachmarkState::new("Title", "Body", 3)
            .with_action_label("More")
            .with_menu_item("Skip tour");
        assert_eq!(state.aria_haspopup(), "menu");
        act(&mut state, CoachmarkAction::ToggleMenu);
        assert!(state.is_menu_open() && state.aria_expanded());
        act(&mut state, CoachmarkAction::DismissMenu);
        assert!(!state.is_menu_open());
        assert!(state.is_open());
        assert_eq!(state.menu().items[0].label, "Skip tour");
    }

    fn targets(view: &View, out: &mut Vec<u32>) {
        if let Some(target) = view.target {
            out.push(target);
        }
        for child in &view.children {
            targets(child, out);
        }
    }

    #[test]
    fn cover_image_shown_by_default_and_full_bleed() {
        // SDD の `showImage` 既定は真。画像がなければ代替面を描く。
        let shown = CoachmarkState::new("Title", "Body", 3).view(Theme::Light, Scale::Desktop);
        let mut found = Vec::new();
        targets(&shown, &mut found);
        assert!(found.contains(&(CoachMarkPart::Container as u32)));
        assert!(found.contains(&(CoachMarkPart::CoverImage as u32)));
        // 容器の余白は 0 (`fullBleed`)、中身の列が余白を持つ。
        assert!(shown.layout.padding.iter().all(|p| p.abs() < 0.01));
        let band = &shown.children[0];
        assert_eq!(band.layout.margin, [0.0, 0.0, 0.0, 0.0]);
        assert!(shown.children[1].layout.padding[0] > 0.0);
        // 渡した画像も同じ帯に入る。
        let with_image = CoachmarkState::new("Title", "Body", 3).view_with_cover_image(
            Theme::Light,
            Scale::Desktop,
            View::boxed().size(320.0, 180.0),
        );
        assert_eq!(with_image.children[0].children.len(), 1);
    }

    #[test]
    fn cover_image_hidden_without_show_image() {
        let hidden = CoachmarkState::new("Title", "Body", 3)
            .with_show_image(false)
            .view_with_cover_image(
                Theme::Light,
                Scale::Desktop,
                View::boxed().size(320.0, 180.0),
            );
        let mut found = Vec::new();
        targets(&hidden, &mut found);
        assert!(!found.contains(&(CoachMarkPart::CoverImage as u32)));
        assert!(hidden.children[0].layout.padding[0] > 0.0);
    }

    #[test]
    fn closed_coachmark_ignores_menu_toggle_and_close_resets_menu() {
        let mut state = CoachmarkState::new("Title", "Body", 1);
        act(&mut state, CoachmarkAction::ToggleMenu);
        act(&mut state, CoachmarkAction::Next);
        assert!(!state.is_open() && !state.is_menu_open());
        act(&mut state, CoachmarkAction::ToggleMenu);
        assert!(!state.is_menu_open());
    }
}
