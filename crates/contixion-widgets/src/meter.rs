//! `Meter` ウィジェット (SWC 準拠)。進捗 `0..=100` を、変種ごとの色の棒で示す。
//!
//! 不変条件: `progress` は常に `0.0..=100.0`。更新は全て `clamp_progress` を通り、`NaN` は 0 になる。
//! 寸法のトークンは `meter-*`。`LevelMeter` と共有する。

use accesskit::{Node, Role};
use contixion_core::{Effect, Reducer};
use contixion_tokens::{Scale, Theme, token_by_name};

use crate::common::{Size, resolve_length_or};
use crate::view::{self, View};

const PROGRESS_MAX: f32 = 100.0;
/// 見出しと棒の縦の間隔 (論理 px)。
const HEAD_GAP: f32 = 4.0;
/// 横置きの見出し・棒・値の間隔 (論理 px)。
const SIDE_GAP: f32 = 8.0;

/// 棒の太さ。
#[must_use]
pub fn thickness(size: Size, scale: Scale) -> f32 {
    let (name, fallback) = match size {
        Size::S => ("meter-thickness-small", 4.0),
        Size::M => ("meter-thickness-medium", 6.0),
        Size::L => ("meter-thickness-large", 8.0),
        Size::XL => ("meter-thickness-extra-large", 10.0),
    };
    resolve_length_or(token_by_name(name), Theme::Light, scale, fallback)
}

/// 棒の幅。既定幅を `最小幅..=最大幅` へ収める。
#[must_use]
pub fn width(scale: Scale) -> f32 {
    let length = |name: &str, fallback: f32| {
        resolve_length_or(token_by_name(name), Theme::Light, scale, fallback)
    };
    let min = length("meter-minimum-width", 48.0);
    let max = length("meter-maximum-width", 768.0).max(min);
    length("meter-default-width", 192.0).clamp(min, max)
}

/// 溝の色。
#[must_use]
pub fn rail_color(theme: Theme, scale: Scale) -> [f32; 4] {
    view::gray(300, theme, scale)
}

/// 進捗を `0.0..=100.0` へ収める。`NaN` は 0。
const fn clamp_progress(value: f32) -> f32 {
    if value.is_nan() {
        0.0
    } else {
        value.clamp(0.0, PROGRESS_MAX)
    }
}

/// 棒の色を決める意味。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum MeterVariant {
    #[default]
    Informative,
    Positive,
    Notice,
    Negative,
}

impl MeterVariant {
    const fn token(self) -> &'static str {
        match self {
            Self::Informative => "informative-visual-color",
            Self::Positive => "positive-visual-color",
            Self::Notice => "notice-visual-color",
            Self::Negative => "negative-visual-color",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct MeterState {
    pub label: Option<String>,
    pub variant: MeterVariant,
    pub size: Size,
    /// 見出しを棒の左に置く。
    pub side_label: bool,
    progress: f32,
}

impl MeterState {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn with_label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// 進捗 (百分率) を設定する。範囲外は端へ収める。
    #[must_use]
    pub const fn with_progress(mut self, progress: f32) -> Self {
        self.progress = clamp_progress(progress);
        self
    }

    #[must_use]
    pub const fn with_variant(mut self, variant: MeterVariant) -> Self {
        self.variant = variant;
        self
    }

    #[must_use]
    pub const fn with_size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    #[must_use]
    pub const fn with_side_label(mut self, side_label: bool) -> Self {
        self.side_label = side_label;
        self
    }

    /// 進捗 (百分率、`0.0..=100.0`)。
    #[must_use]
    pub const fn progress(&self) -> f32 {
        self.progress
    }

    /// 進捗の比率 (`0.0..=1.0`)。
    #[must_use]
    pub const fn ratio(&self) -> f32 {
        self.progress / PROGRESS_MAX
    }

    #[must_use]
    pub fn fill_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        view::token_color(self.variant.token(), theme, scale)
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::Meter
    }

    #[must_use]
    pub fn node(&self) -> Node {
        let mut node = Node::new(Role::Meter);
        if let Some(label) = &self.label {
            node.set_label(label.as_str());
        }
        node.set_numeric_value(f64::from(self.progress));
        node.set_min_numeric_value(0.0);
        node.set_max_numeric_value(f64::from(PROGRESS_MAX));
        node
    }

    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let length = width(scale);
        let fs = view::font(self.size, scale);
        let fg = view::content_color(theme, scale, false);
        let text = |content: &str| View::text(content, fs, 400.0, fg);
        let label = self.label.as_deref().map(&text);
        let value = text(&format!("{:.0}%", self.progress));
        let bar = view::bar(
            length * self.ratio(),
            thickness(self.size, scale),
            rail_color(theme, scale),
            self.fill_color(theme, scale),
        );
        if self.side_label {
            View::row()
                .gap(SIDE_GAP)
                .align_center()
                .with_all(label)
                .with(bar.width(length))
                .with(value)
        } else {
            let head = View::row()
                .between()
                .align_center()
                .with_all(label)
                .with(value);
            View::column()
                .width(length)
                .gap(HEAD_GAP)
                .stretch()
                .with(head)
                .with(bar)
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum MeterAction {
    SetProgress(f32),
    SetVariant(MeterVariant),
}

#[derive(Debug, Default, Clone, Copy)]
pub struct Meter;

impl Reducer for Meter {
    type State = MeterState;
    type Action = MeterAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            MeterAction::SetProgress(progress) => state.progress = clamp_progress(progress),
            MeterAction::SetVariant(variant) => state.variant = variant,
        }
        Effect::none()
    }
}
