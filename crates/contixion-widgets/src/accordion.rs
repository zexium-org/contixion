//! Accordion ウィジェット (SDD 準拠)。
//!
//! SDD の `items`, `is_open`, `content`, `is_multiple` は未対応。項目は `items` と `open_indexes` が保持する。

use contixion_design_data::components::{AccordionDensity, AccordionSize};
use std::ops::{Deref, DerefMut};
use std::time::Duration;

use contixion_widgets_core::{MotionPreference, Presence};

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

#[derive(Debug, Clone, PartialEq, Default)]
pub struct AccordionState {
    pub options: AccordionOptions,
    pub items: Vec<AccordionItem>,
    /// 論理的な開閉。即時に切り替わる。
    pub open_indexes: Vec<usize>,
    pub hovered: Option<usize>,
    pub focused: Option<usize>,
    pub active: Option<usize>,
    /// 項目ごとの表示の存在遷移。高さと不透明度が追随する。
    presences: Vec<Presence>,
    preference: MotionPreference,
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
        self.presences.clear();
        self
    }

    #[must_use]
    pub fn with_open_indexes(mut self, indexes: impl IntoIterator<Item = usize>) -> Self {
        self.open_indexes = indexes.into_iter().collect();
        self.open_indexes.sort_unstable();
        self.open_indexes.dedup();
        self.presences.clear();
        self
    }

    /// モーション設定を与える。縮小設定では開閉が即時になる。
    #[must_use]
    pub fn with_motion_preference(mut self, preference: MotionPreference) -> Self {
        self.set_motion_preference(preference);
        self
    }

    pub fn set_motion_preference(&mut self, preference: MotionPreference) {
        self.preference = preference;
        for presence in &mut self.presences {
            presence.set_preference(preference);
        }
    }

    #[must_use]
    pub const fn motion_preference(&self) -> MotionPreference {
        self.preference
    }

    /// 項目 `index` の表示進行率 `0.0..=1.0`。高さと不透明度に使う。
    #[must_use]
    pub fn presence_value(&self, index: usize) -> f32 {
        let open = self.open_indexes.contains(&index);
        match self.presences.get(index) {
            Some(presence) => presence.effective_value(open),
            None if open => 1.0,
            None => 0.0,
        }
    }

    /// 開閉の遷移中か。
    #[must_use]
    pub fn animating(&self) -> bool {
        self.presences.iter().any(Presence::is_animating)
    }

    /// 時間を進める。まだ遷移中なら真を返す。
    pub fn tick(&mut self, dt: Duration) -> bool {
        let mut running = false;
        for presence in &mut self.presences {
            running |= presence.advance(dt);
        }
        running
    }

    /// 項目ごとの存在遷移を `needed` 件まで補う。補う分は現在の論理開閉で静止させる。
    fn ensure_presences(&mut self, needed: usize) {
        while self.presences.len() < needed {
            let index = self.presences.len();
            let mut presence = Presence::new(self.open_indexes.contains(&index));
            presence.set_preference(self.preference);
            self.presences.push(presence);
        }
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
    /// 経過時間を進める。ホストのフレーム周期で送る。
    Tick(Duration),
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
                    state.ensure_presences(state.items.len().max(idx + 1));
                    let open = if let Some(pos) = state.open_indexes.iter().position(|&i| i == idx)
                    {
                        state.open_indexes.remove(pos);
                        false
                    } else {
                        state.open_indexes.push(idx);
                        state.open_indexes.sort_unstable();
                        true
                    };
                    if let Some(presence) = state.presences.get_mut(idx) {
                        presence.set_open(open);
                    }
                }
            }
            AccordionAction::Tick(dt) => {
                state.tick(dt);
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
            let presence = self.presence_value(i);
            if presence > 0.0 {
                let content = View::row().pad(32.0, 4.0, 12.0, 12.0).with(View::text(
                    item.content.clone(),
                    fs,
                    400.0,
                    fg,
                ));
                v = v.with(if presence >= 1.0 {
                    content
                } else {
                    // 遷移中は推定した内容高さへ進行率を掛けて切り取る。
                    // 静止時 (進行率 1) は自然高さのままなので描画は従来どおり。
                    View::clip()
                        .height(content_height_estimate(&item.content, fs) * presence)
                        .with(content.opacity(presence))
                });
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

/// 内容行の推定高さ。上下余白 4 + 12 と、最小幅 240 から左右余白を引いた
/// 幅での折り返し行数 × 行高。実測ではないため、遷移完了時に自然高さへ
/// 寄せる (静止描画は推定値を使わない)。
fn content_height_estimate(content: &str, font_size: f32) -> f32 {
    let text_width: f32 = content
        .chars()
        .map(|c| if c.is_ascii() { 0.5 } else { 1.0 } * font_size)
        .sum();
    let available = 240.0 - 32.0 - 12.0;
    let lines = (text_width / available).ceil().max(1.0);
    16.0 + lines * font_size * 1.4
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_state() -> AccordionState {
        AccordionState::new()
            .with_item(AccordionItem::new("A", "Content A"))
            .with_item(AccordionItem::new("B", "Content B"))
    }

    #[test]
    fn toggle_animates_height_presence_and_settles() {
        let mut state = sample_state();
        Accordion.reduce(&mut state, AccordionAction::Toggle(0));
        assert_eq!(state.open_indexes, vec![0]);
        assert!(state.animating());
        assert_eq!(state.presence_value(0), 0.0);
        Accordion.reduce(
            &mut state,
            AccordionAction::Tick(Duration::from_millis(100)),
        );
        let mid = state.presence_value(0);
        assert!(mid > 0.0 && mid < 1.0, "mid={mid}");
        assert_eq!(state.presence_value(1), 0.0);
        Accordion.reduce(
            &mut state,
            AccordionAction::Tick(Duration::from_millis(500)),
        );
        assert!(!state.animating());
        assert_eq!(state.presence_value(0), 1.0);
        // 閉じても退場完了までは表示が残る。
        Accordion.reduce(&mut state, AccordionAction::Toggle(0));
        assert!(state.open_indexes.is_empty());
        assert!(state.presence_value(0) > 0.0);
        Accordion.reduce(
            &mut state,
            AccordionAction::Tick(Duration::from_millis(500)),
        );
        assert_eq!(state.presence_value(0), 0.0);
    }

    #[test]
    fn direct_assignment_and_reduced_motion_are_immediate() {
        // 直接代入 (conformance scene) は遷移なしで最終表示になる。
        let mut state = sample_state();
        state.open_indexes = vec![1];
        assert_eq!(state.presence_value(1), 1.0);
        assert!(!state.animating());
        // 縮小設定では Toggle が即時完了する。
        let mut state = sample_state().with_motion_preference(MotionPreference::Reduced);
        Accordion.reduce(&mut state, AccordionAction::Toggle(0));
        assert!(!state.animating());
        assert_eq!(state.presence_value(0), 1.0);
    }
}
