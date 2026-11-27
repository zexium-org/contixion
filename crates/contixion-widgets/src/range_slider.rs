//! `RangeSlider` ウィジェット (S2)。2 つのつまみで区間 `start..=end` を選ぶ。
//!
//! 不変条件: `min ≤ start`、`start + min_distance ≤ end`、`end ≤ max`。
//! 値の更新は全て `bound` を通り、範囲外の入力は最寄りの許容値へ寄る。
//! 描画は `view::slider_track` を Slider と共用し、トークンは `slider-*` を使う。
//! `label`・`size`・`min_value`・`max_value`・`step`・`is_disabled` は `SliderOptions` が単一の保持先である。
//! `options` は非公開で、変更は不変条件を保つ `with_*` と reducer を通す。

use std::ops::Deref;

use crate::tokens::{Scale, Theme};
use accesskit::{Node, Role};
use contixion_core::{Effect, Reducer};

use crate::common::Size;
use crate::slider::{SliderOptions, SliderSize, TRACK_WIDTH, handle_size, labeled, ratio, track};
use crate::view::{self, View};

/// 区間の端のつまみ。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RangeHandle {
    Start,
    End,
}

impl RangeHandle {
    const fn name(self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::End => "end",
        }
    }
}

/// `value` を `lo..=hi` へ収める。`hi < lo` のとき `lo` を返す。`clamp` と違い panic しない。
const fn bound(value: f64, lo: f64, hi: f64) -> f64 {
    value.max(lo).min(hi.max(lo))
}

#[derive(Debug, Clone, PartialEq)]
pub struct RangeSliderState {
    options: SliderOptions,
    /// 押下中のつまみ。
    pub active: Option<RangeHandle>,
    pub hovered: bool,
    pub focused: bool,
    start: f64,
    end: f64,
    min_distance: f64,
}

impl Deref for RangeSliderState {
    type Target = SliderOptions;

    fn deref(&self) -> &Self::Target {
        &self.options
    }
}

impl RangeSliderState {
    /// 範囲 `min..=max` の全域を選んだ状態。`min > max` なら入れ替える。刻みは 1、最小間隔は 0。
    #[must_use]
    pub fn new(label: impl Into<String>, min: f64, max: f64) -> Self {
        let (min, max) = if min <= max { (min, max) } else { (max, min) };
        Self {
            options: SliderOptions {
                label: Some(label.into()),
                min_value: min,
                max_value: max,
                step: 1.0,
                size: SliderSize::M,
                is_range: true,
                ..SliderOptions::default()
            },
            active: None,
            hovered: false,
            focused: false,
            start: min,
            end: max,
            min_distance: 0.0,
        }
    }

    #[must_use]
    pub fn with_size(mut self, size: Size) -> Self {
        self.options.size = size.into();
        self
    }

    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.options.is_disabled = disabled;
        self
    }

    #[must_use]
    pub fn label(&self) -> &str {
        self.options.label.as_deref().unwrap_or("")
    }

    #[must_use]
    pub fn size(&self) -> Size {
        Size::from(self.options.size)
    }

    /// 刻み。負値は 0 (刻みなし) とする。
    #[must_use]
    pub const fn with_step(mut self, step: f64) -> Self {
        self.options.step = step.max(0.0);
        self
    }

    /// 最小間隔。`0..=(max - min)` へ収め、現在の値を不変条件へ寄せる。
    #[must_use]
    pub const fn with_min_distance(mut self, min_distance: f64) -> Self {
        self.min_distance = min_distance;
        self.settle()
    }

    /// 値を設定し、不変条件へ寄せる。
    #[must_use]
    pub const fn with_values(mut self, start: f64, end: f64) -> Self {
        self.start = start;
        self.end = end;
        self.settle()
    }

    const fn settle(mut self) -> Self {
        self.min_distance = bound(
            self.min_distance,
            0.0,
            self.options.max_value - self.options.min_value,
        );
        self.start = bound(
            self.start,
            self.options.min_value,
            self.options.max_value - self.min_distance,
        );
        self.end = bound(
            self.end,
            self.start + self.min_distance,
            self.options.max_value,
        );
        self
    }

    #[must_use]
    pub const fn start(&self) -> f64 {
        self.start
    }

    #[must_use]
    pub const fn end(&self) -> f64 {
        self.end
    }

    #[must_use]
    pub const fn min_distance(&self) -> f64 {
        self.min_distance
    }

    #[must_use]
    pub const fn value(&self, handle: RangeHandle) -> f64 {
        match handle {
            RangeHandle::Start => self.start,
            RangeHandle::End => self.end,
        }
    }

    /// `handle` が取れる値の範囲 `[下限, 上限]`。
    #[must_use]
    pub const fn bounds(&self, handle: RangeHandle) -> [f64; 2] {
        match handle {
            RangeHandle::Start => [
                self.options.min_value,
                (self.end - self.min_distance).max(self.options.min_value),
            ],
            RangeHandle::End => [
                (self.start + self.min_distance).min(self.options.max_value),
                self.options.max_value,
            ],
        }
    }

    const fn set(&mut self, handle: RangeHandle, value: f64) {
        let [lo, hi] = self.bounds(handle);
        let value = bound(value, lo, hi);
        match handle {
            RangeHandle::Start => self.start = value,
            RangeHandle::End => self.end = value,
        }
    }

    /// 軌道全幅に対する位置 `fraction` (0.0..=1.0) を、つまみの中心が動く範囲の比率へ直す。
    #[must_use]
    pub fn ratio_at(&self, fraction: f32, scale: Scale) -> f32 {
        let handle = handle_size(self.size(), scale);
        let travel = TRACK_WIDTH - handle;
        (fraction
            .clamp(0.0, 1.0)
            .mul_add(TRACK_WIDTH, -(handle / 2.0))
            / travel)
            .clamp(0.0, 1.0)
    }

    fn raw_at(&self, position: f32) -> f64 {
        f64::from(position.clamp(0.0, 1.0)).mul_add(
            self.options.max_value - self.options.min_value,
            self.options.min_value,
        )
    }

    /// 比率 `position` (0.0..=1.0) の値。`step` が正なら `min` からの刻みへ丸める。
    #[must_use]
    pub fn value_at(&self, position: f32) -> f64 {
        let raw = self.raw_at(position);
        if self.options.step > 0.0 {
            ((raw - self.options.min_value) / self.options.step)
                .round()
                .mul_add(self.options.step, self.options.min_value)
        } else {
            raw
        }
    }

    /// 比率 `position` に近いつまみ。2 つのつまみの中点より下なら `Start`、上なら `End`。
    /// 中点上では、範囲の下半分なら `End`、上半分なら `Start` を返す。重なったつまみを、動かせる側へ引き離すため。
    #[must_use]
    pub fn handle_near(&self, position: f32) -> RangeHandle {
        let raw = self.raw_at(position);
        let mid = f64::midpoint(self.start, self.end);
        if raw < mid {
            RangeHandle::Start
        } else if raw > mid {
            RangeHandle::End
        } else if raw >= f64::midpoint(self.options.min_value, self.options.max_value) {
            RangeHandle::Start
        } else {
            RangeHandle::End
        }
    }

    /// 各つまみは `Role::Slider` として公開する。
    #[must_use]
    pub const fn role(&self) -> Role {
        Role::Slider
    }

    #[must_use]
    pub fn handle_node(&self, handle: RangeHandle) -> Node {
        let [lo, hi] = self.bounds(handle);
        let mut node = Node::new(Role::Slider);
        node.set_label(format!("{} ({})", self.label(), handle.name()));
        node.set_numeric_value(self.value(handle));
        node.set_min_numeric_value(lo);
        node.set_max_numeric_value(hi);
        if self.options.step > 0.0 {
            node.set_numeric_value_step(self.options.step);
        }
        if self.options.is_disabled {
            node.set_disabled();
        }
        node
    }

    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let track = track(self.size(), self.options.is_disabled, theme, scale);
        let (from, to) = (
            ratio(self.start, self.options.min_value, self.options.max_value),
            ratio(self.end, self.options.min_value, self.options.max_value),
        );
        let enabled = !self.options.is_disabled;
        let state = |handle: RangeHandle| {
            view::Interaction {
                hovered: self.hovered,
                focused: self.focused,
                active: self.active == Some(handle),
            }
            .when(enabled)
        };
        let control = view::slider_track(
            &track,
            [track.center_x(from), track.center_x(to)],
            &[
                (from, state(RangeHandle::Start)),
                (to, state(RangeHandle::End)),
            ],
        );
        labeled(
            self.size(),
            self.options.is_disabled,
            (self.label(), format!("{} – {}", self.start, self.end)),
            theme,
            scale,
            control,
        )
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum RangeSliderAction {
    SetStart(f64),
    SetEnd(f64),
    StepUp(RangeHandle),
    StepDown(RangeHandle),
    Press(RangeHandle),
    Release,
    SetHovered(bool),
    SetFocused(bool),
    SetDisabled(bool),
}

impl RangeSliderAction {
    /// `handle` の値を `value` にする動作。
    #[must_use]
    pub const fn set(handle: RangeHandle, value: f64) -> Self {
        match handle {
            RangeHandle::Start => Self::SetStart(value),
            RangeHandle::End => Self::SetEnd(value),
        }
    }
}

#[derive(Debug, Default, Clone, Copy)]
pub struct RangeSlider;

contixion_widgets_core::impl_interactive!(RangeSliderState, RangeSlider, RangeSliderAction {
    set_hovered => SetHovered,
    set_focused => SetFocused,
});

impl Reducer for RangeSlider {
    type State = RangeSliderState;
    type Action = RangeSliderAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        if state.options.is_disabled && !matches!(action, RangeSliderAction::SetDisabled(_)) {
            return Effect::none();
        }
        match action {
            RangeSliderAction::SetStart(value) => state.set(RangeHandle::Start, value),
            RangeSliderAction::SetEnd(value) => state.set(RangeHandle::End, value),
            RangeSliderAction::StepUp(handle) => {
                state.set(handle, state.value(handle) + state.options.step);
            }
            RangeSliderAction::StepDown(handle) => {
                state.set(handle, state.value(handle) - state.options.step);
            }
            RangeSliderAction::Press(handle) => state.active = Some(handle),
            RangeSliderAction::Release => state.active = None,
            RangeSliderAction::SetHovered(hovered) => state.hovered = hovered,
            RangeSliderAction::SetFocused(focused) => state.focused = focused,
            RangeSliderAction::SetDisabled(disabled) => {
                state.options.is_disabled = disabled;
                if disabled {
                    state.active = None;
                }
            }
        }
        Effect::none()
    }
}
