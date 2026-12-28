//! Popover ウィジェット (SDD 準拠)。

use std::ops::{Deref, DerefMut};
use std::time::Duration;

use crate::tokens::{Scale, Theme, TokenName};
use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_design_data::components::PopoverOptions;
pub use contixion_design_data::components::PopoverPlacement;
use contixion_widgets_core::{MotionPreference, Presence};

use crate::common::{resolve_color_or, resolve_length_or};

#[derive(Debug, Clone, PartialEq, Default)]
pub struct PopoverState {
    pub options: PopoverOptions,
    /// 論理的な開閉。即時に切り替わり、`aria-expanded` 等はこちらを反映する。
    pub open: bool,
    /// 表示の存在遷移。退場の完了まで面を残す。
    presence: Presence,
}

impl Deref for PopoverState {
    type Target = PopoverOptions;
    fn deref(&self) -> &Self::Target {
        &self.options
    }
}

impl DerefMut for PopoverState {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.options
    }
}

impl PopoverState {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn with_options(mut self, options: PopoverOptions) -> Self {
        self.options = options;
        self
    }

    #[must_use]
    pub fn with_open(mut self, open: bool) -> Self {
        self.open = open;
        self.presence.snap(open);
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

    /// 論理的に開いているか。トリガーの `aria-expanded` に対応する。
    #[must_use]
    pub const fn is_open(&self) -> bool {
        self.open
    }

    /// `aria-expanded` に対応する開閉状態。遷移中でも即時に切り替わる。
    #[must_use]
    pub const fn aria_expanded(&self) -> bool {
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
    pub const fn with_placement(mut self, placement: PopoverPlacement) -> Self {
        self.options.placement = placement;
        self
    }

    #[must_use]
    pub const fn with_container_padding(mut self, padding: f64) -> Self {
        self.options.container_padding = padding;
        self
    }

    #[must_use]
    pub const fn with_cross_offset(mut self, offset: f64) -> Self {
        self.options.cross_offset = offset;
        self
    }

    #[must_use]
    pub const fn with_offset(mut self, offset: f64) -> Self {
        self.options.offset = offset;
        self
    }

    #[must_use]
    pub const fn with_width(mut self, width: f64) -> Self {
        self.options.width = Some(width);
        self
    }

    #[must_use]
    pub const fn with_height(mut self, height: f64) -> Self {
        self.options.height = Some(height);
        self
    }

    #[must_use]
    pub const fn with_hidden_tip(mut self, hidden: bool) -> Self {
        self.options.hide_tip = hidden;
        self
    }

    #[must_use]
    pub fn tip_height(&self, scale: Scale) -> f32 {
        resolve_length_or(Some(TokenName::PopoverTipHeight), Theme::Light, scale, 8.0)
    }

    #[must_use]
    pub fn tip_width(&self, scale: Scale) -> f32 {
        resolve_length_or(Some(TokenName::PopoverTipWidth), Theme::Light, scale, 16.0)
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
        Role::Group
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PopoverAction {
    Open,
    Close,
    Toggle,
    SetPlacement(PopoverPlacement),
    /// 経過時間を進める。ホストのフレーム周期で送る。
    Tick(Duration),
}

#[derive(Debug, Default, Clone, Copy)]
pub struct Popover;

impl Reducer for Popover {
    type State = PopoverState;
    type Action = PopoverAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            PopoverAction::Open => {
                state.set_open(true);
            }
            PopoverAction::Close => {
                state.set_open(false);
            }
            PopoverAction::Toggle => {
                state.set_open(!state.open);
            }
            PopoverAction::Tick(dt) => {
                state.tick(dt);
            }
            PopoverAction::SetPlacement(p) => {
                state.options.placement = p;
            }
        }
        Effect::none()
    }
}

use crate::view::{self, View};

impl PopoverState {
    #[must_use]
    pub fn view_with(&self, theme: Theme, scale: Scale, content: Vec<View>) -> View {
        if !self.is_present() {
            return View::empty();
        }
        let presence = self.presence_value();
        view::surface(theme, scale)
            .at(0.0, (1.0 - presence) * 4.0)
            .opacity(presence)
            .min_size(120.0, 64.0)
            .pad_all(16.0)
            .gap(8.0)
            .with_all(content)
    }

    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        self.view_with(theme, scale, Vec::new())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn presence_enters_and_exits() {
        let mut popover = Popover;
        let mut state = PopoverState::new();
        assert!(!state.is_present());
        popover.reduce(&mut state, PopoverAction::Open);
        // aria-expanded は即時、表示は遷移する。
        assert!(state.aria_expanded() && state.is_present() && state.animating());
        popover.reduce(&mut state, PopoverAction::Tick(Duration::from_millis(100)));
        let mid = state.view_with(
            Theme::Light,
            Scale::Desktop,
            vec![View::text("x", 12.0, 400.0, [0.0, 0.0, 0.0, 1.0])],
        );
        assert!(mid.node_count() > 1 && mid.paint.fill[3] < 1.0);
        popover.reduce(&mut state, PopoverAction::Tick(Duration::from_millis(500)));
        assert_eq!(state.presence_value(), 1.0);
        popover.reduce(&mut state, PopoverAction::Close);
        assert!(!state.aria_expanded() && state.is_present());
        popover.reduce(&mut state, PopoverAction::Tick(Duration::from_millis(500)));
        assert!(!state.is_present());
        assert_eq!(state.view(Theme::Light, Scale::Desktop).node_count(), 1);
    }
}
