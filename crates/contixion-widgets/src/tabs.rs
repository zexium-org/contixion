//! Tabs ウィジェット (SDD 準拠)。
//!
//! SDD の `items` は `items` が保持する。

use contixion_design_data::components::{TabsDensity, TabsKeyboardActivation, TabsSize};
use std::ops::{Deref, DerefMut};
use std::time::Duration;

use contixion_widgets_core::{
    BlendTransition, Easing, Lerp, MotionPreference, TRANSITION_DURATION,
};

use crate::common::resolve_color_or;
use crate::tokens::{Scale, Theme, TokenName, TokenValue, resolve};
use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_design_data::components::{TabsOptions, TabsOrientation};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TabItem {
    pub label: String,
    pub disabled: bool,
    /// 閉じる印を持つ。
    pub closable: bool,
}

impl TabItem {
    /// 閉じる印を持たせる。
    #[must_use]
    pub const fn with_closable(mut self, closable: bool) -> Self {
        self.closable = closable;
        self
    }

    #[must_use]
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            disabled: false,
            closable: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct TabsState {
    pub options: TabsOptions,
    pub items: Vec<TabItem>,
    /// 論理的な選択。即時に切り替わる。
    pub selected_index: usize,
    pub compact: bool,
    pub quiet: bool,
    pub focused: Option<usize>,
    /// indicator の位置遷移。選択添字の重み分布で表す。
    indicator: BlendTransition<usize>,
}

impl Deref for TabsState {
    type Target = TabsOptions;
    fn deref(&self) -> &Self::Target {
        &self.options
    }
}

impl DerefMut for TabsState {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.options
    }
}

impl TabsState {
    #[must_use]
    pub fn is_vertical(&self) -> bool {
        self.options.orientation == TabsOrientation::Vertical
    }

    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn with_options(mut self, options: TabsOptions) -> Self {
        self.options = options;
        self
    }

    #[must_use]
    pub fn with_item(mut self, item: TabItem) -> Self {
        self.items.push(item);
        self
    }

    #[must_use]
    pub fn with_items(mut self, items: impl IntoIterator<Item = TabItem>) -> Self {
        self.items = items.into_iter().collect();
        self
    }

    #[must_use]
    pub const fn with_selected_index(mut self, index: usize) -> Self {
        self.selected_index = index;
        self
    }

    /// モーション設定を与える。縮小設定では indicator が即時に移る。
    #[must_use]
    pub fn with_motion_preference(mut self, preference: MotionPreference) -> Self {
        self.indicator.set_preference(preference);
        self
    }

    pub fn set_motion_preference(&mut self, preference: MotionPreference) {
        self.indicator.set_preference(preference);
    }

    #[must_use]
    pub const fn motion_preference(&self) -> MotionPreference {
        self.indicator.preference()
    }

    /// indicator の重み分布。静止時は選択添字だけが重み 1。
    /// 直接代入で選択が変わった静止状態では代入先を即時に反映する。
    #[must_use]
    pub fn indicator_weights(&self) -> Vec<(usize, f32)> {
        if self.selected_index == self.indicator.target() || self.indicator.is_animating() {
            self.indicator.weights()
        } else {
            vec![(self.selected_index, 1.0)]
        }
    }

    /// indicator の中心位置 (添字単位)。遷移中は端点間を滑らかに移る。
    #[must_use]
    pub fn indicator_position(&self) -> f32 {
        self.indicator_weights()
            .iter()
            .map(|&(index, weight)| index as f32 * weight)
            .sum()
    }

    /// indicator の遷移中か。
    #[must_use]
    pub fn animating(&self) -> bool {
        self.indicator.is_animating()
    }

    /// 時間を進める。まだ遷移中なら真を返す。
    pub fn tick(&mut self, dt: Duration) -> bool {
        self.indicator.advance(dt)
    }

    #[must_use]
    pub const fn with_compact(mut self, compact: bool) -> Self {
        self.compact = compact;
        self
    }

    #[must_use]
    pub const fn with_quiet(mut self, quiet: bool) -> Self {
        self.quiet = quiet;
        self
    }

    #[must_use]
    pub const fn with_density(mut self, density: TabsDensity) -> Self {
        self.options.density = density;
        self
    }

    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.options.is_disabled = disabled;
        self
    }

    #[must_use]
    pub const fn with_keyboard_activation(mut self, activation: TabsKeyboardActivation) -> Self {
        self.options.keyboard_activation = activation;
        self
    }

    #[must_use]
    pub const fn with_orientation(mut self, orientation: TabsOrientation) -> Self {
        self.options.orientation = orientation;
        self
    }

    #[must_use]
    pub const fn with_size(mut self, size: TabsSize) -> Self {
        self.options.size = size;
        self
    }

    #[must_use]
    pub fn item_height(&self, scale: Scale) -> f32 {
        let tok = if self.compact {
            TokenName::TabItemCompactHeightMedium
        } else {
            TokenName::TabItemHeightMedium
        };
        match resolve(tok, Theme::Light, scale) {
            Some(TokenValue::Length(v)) => v,
            _ => 48.0,
        }
    }

    #[must_use]
    pub fn indicator_thickness(&self, scale: Scale) -> f32 {
        match resolve(
            TokenName::TabSelectionIndicatorThickness,
            Theme::Light,
            scale,
        ) {
            Some(TokenValue::Length(v)) => v,
            _ => 2.0,
        }
    }

    #[must_use]
    pub(crate) fn accent_color(theme: Theme, scale: Scale) -> [f32; 4] {
        resolve_color_or(
            Some(TokenName::AccentContentColorDefault),
            theme,
            scale,
            [0.23, 0.39, 0.98, 1.0],
        )
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::TabList
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TabsAction {
    SelectTab(usize),
    /// 経過時間を進める。ホストのフレーム周期で送る。
    Tick(Duration),
    SetCompact(bool),
    /// 無効な項目と範囲外は `None` にする。
    SetFocused(Option<usize>),
}

pub struct Tabs;

impl Reducer for Tabs {
    type State = TabsState;
    type Action = TabsAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            TabsAction::SelectTab(idx) => {
                if state.selected_index != idx {
                    // 直接代入で静止していた場合は代入先から遷移を始める。
                    if !state.indicator.is_animating()
                        && state.indicator.target() != state.selected_index
                    {
                        state.indicator.snap(state.selected_index);
                    }
                    state.selected_index = idx;
                    state
                        .indicator
                        .set(idx, TRANSITION_DURATION, Easing::Standard);
                }
            }
            TabsAction::Tick(dt) => {
                state.tick(dt);
            }
            TabsAction::SetCompact(c) => {
                state.compact = c;
            }
            TabsAction::SetFocused(index) => {
                state.focused =
                    index.filter(|&i| state.items.get(i).is_some_and(|tab| !tab.disabled));
            }
        }
        Effect::none()
    }
}

use crate::view::{self, View};
use contixion_icons::IconName;

/// 閉じる印の `View::target`。ホストが項目の番号へ置き換える。
pub const TAB_CLOSE_PART: u32 = 1;

impl TabsState {
    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let fs = view::font(crate::common::Size::M, scale);
        let accent = Self::accent_color(theme, scale);
        let thickness = self.indicator_thickness(scale);
        let vertical = self.is_vertical();
        let mut list = if vertical {
            View::column()
        } else {
            View::row()
        }
        .gap(24.0 - view::RING_WIDTH - view::RING_WIDTH);
        let weights = self.indicator_weights();
        let position: f32 = weights
            .iter()
            .map(|&(index, weight)| index as f32 * weight)
            .sum();
        let animating = self.animating();
        for (i, item) in self.items.iter().enumerate() {
            let selected = i == self.selected_index;
            let strength = weights
                .iter()
                .filter(|&&(index, _)| index == i)
                .map(|&(_, weight)| weight)
                .sum::<f32>();
            let color = if item.disabled {
                view::content_color(theme, scale, true)
            } else if strength <= 0.0 {
                view::subdued_color(theme, scale)
            } else if strength >= 1.0 {
                view::content_color(theme, scale, false)
            } else {
                view::subdued_color(theme, scale)
                    .lerp(view::content_color(theme, scale, false), strength)
            };
            let ring = if self.focused == Some(i) {
                view::token_color("focus-indicator-color", theme, scale)
            } else {
                view::CLEAR
            };
            let close = item
                .closable
                .then(|| View::icon(IconName::Close, fs, color).target(TAB_CLOSE_PART));
            let label = View::row()
                .min_height(self.item_height(scale))
                .align_center()
                .gap(8.0)
                .radius(4.0)
                .border(view::RING_WIDTH, ring)
                .with(View::text(
                    item.label.clone(),
                    fs,
                    if selected { 700.0 } else { 400.0 },
                    color,
                ))
                .with_all(close);
            // 遷移中は indicator を添字空間の区間 [位置, 位置+1] として扱い、
            // 各項目内では比率 (margin/width 相当) で切り取る。静止時は従来どおり。
            let indicator = if animating {
                let start = (position - i as f32).clamp(0.0, 1.0);
                let end = (position + 1.0 - i as f32).clamp(0.0, 1.0);
                indicator_segment(vertical, thickness, accent, start, end)
            } else if vertical {
                View::boxed()
                    .width(thickness)
                    .fill(if selected { accent } else { view::CLEAR })
            } else {
                View::boxed()
                    .height(thickness)
                    .fill(if selected { accent } else { view::CLEAR })
            };
            list = list.with(if vertical {
                View::row().gap(12.0).with(indicator).with(label)
            } else {
                View::column().stretch().with(label).with(indicator)
            });
        }
        if vertical || self.quiet {
            return list;
        }
        View::column().stretch().with(list).with(
            View::boxed()
                .height(thickness)
                .fill(view::gray(200, theme, scale)),
        )
    }
}

/// indicator の区間 `[start, end]` (項目内の比率) を、両端の余白と本体の
/// `grow` 比率で表す。区間が空なら透明な面だけを置く。
fn indicator_segment(
    vertical: bool,
    thickness: f32,
    accent: [f32; 4],
    start: f32,
    end: f32,
) -> View {
    let coverage = (end - start).max(0.0);
    if coverage <= 0.0 {
        return if vertical {
            View::boxed().width(thickness)
        } else {
            View::boxed().height(thickness)
        };
    }
    let bar = View::boxed().grow(coverage).fill(accent);
    let lead = View::boxed().grow(start);
    let trail = View::boxed().grow(1.0 - end);
    if vertical {
        View::column()
            .width(thickness)
            .with(lead)
            .with(bar)
            .with(trail)
    } else {
        View::row()
            .height(thickness)
            .with(lead)
            .with(bar)
            .with(trail)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_state() -> TabsState {
        TabsState::new()
            .with_item(TabItem::new("One"))
            .with_item(TabItem::new("Two"))
            .with_item(TabItem::new("Three"))
    }

    #[test]
    fn select_tab_moves_indicator_and_settles() {
        let mut state = sample_state();
        assert_eq!(state.indicator_position(), 0.0);
        Tabs.reduce(&mut state, TabsAction::SelectTab(2));
        assert_eq!(state.selected_index, 2);
        assert!(state.animating());
        assert_eq!(state.indicator_position(), 0.0);
        Tabs.reduce(&mut state, TabsAction::Tick(Duration::from_millis(100)));
        let mid = state.indicator_position();
        assert!(mid > 0.0 && mid < 2.0, "mid={mid}");
        let total: f32 = state.indicator_weights().iter().map(|(_, w)| *w).sum();
        assert!((total - 1.0).abs() < 1e-6);
        Tabs.reduce(&mut state, TabsAction::Tick(Duration::from_millis(500)));
        assert!(!state.animating());
        assert_eq!(state.indicator_position(), 2.0);
        assert_eq!(state.indicator_weights(), vec![(2, 1.0)]);
    }

    #[test]
    fn direct_assignment_and_reduced_motion_are_immediate() {
        let mut state = sample_state();
        state.selected_index = 1;
        assert_eq!(state.indicator_position(), 1.0);
        assert!(!state.animating());
        // 直接代入後の選択変更は代入先から遷移する。
        Tabs.reduce(&mut state, TabsAction::SelectTab(2));
        assert_eq!(state.indicator_position(), 1.0);
        let mut state = sample_state().with_motion_preference(MotionPreference::Reduced);
        Tabs.reduce(&mut state, TabsAction::SelectTab(2));
        assert!(!state.animating());
        assert_eq!(state.indicator_position(), 2.0);
    }
}
