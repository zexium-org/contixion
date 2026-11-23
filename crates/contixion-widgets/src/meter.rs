//! `Meter` ウィジェット (SDD 準拠)。進捗 `0..=100` を、変種ごとの色の棒で示す。
//!
//! 不変条件: `progress` は常に `0.0..=100.0`。更新は全て `clamp_progress` を通り、`NaN` は 0 になる。
//! 寸法のトークンは `meter-*`。`LevelMeter` と共有する。

use std::ops::{Deref, DerefMut};

use accesskit::{Node, Role};
use contixion_core::{Effect, Reducer};
pub use contixion_design_data::components::MeterVariant;
use contixion_design_data::components::{MeterOptions, MeterPart, MeterSize};
use contixion_tokens::{Scale, Theme, token_by_name};

use crate::common::{Size, resolve_length_or};
use crate::view::{self, View};

impl From<Size> for MeterSize {
    fn from(s: Size) -> Self {
        match s {
            Size::S => Self::S,
            Size::M => Self::M,
            Size::L => Self::L,
            Size::XL => Self::Xl,
        }
    }
}

impl From<MeterSize> for Size {
    fn from(s: MeterSize) -> Self {
        match s {
            MeterSize::S => Self::S,
            MeterSize::M => Self::M,
            MeterSize::L => Self::L,
            MeterSize::Xl => Self::XL,
        }
    }
}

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

const fn variant_token(variant: MeterVariant) -> &'static str {
    match variant {
        MeterVariant::Informative => "informative-visual-color",
        MeterVariant::Positive => "positive-visual-color",
        MeterVariant::Notice => "notice-visual-color",
        MeterVariant::Negative => "negative-visual-color",
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct MeterState {
    pub options: MeterOptions,
    pub label: Option<String>,
    pub variant: MeterVariant,
    pub size: Size,
    /// 見出しを棒の左に置く。
    pub side_label: bool,
    progress: f32,
}

impl Deref for MeterState {
    type Target = MeterOptions;
    fn deref(&self) -> &Self::Target {
        &self.options
    }
}

impl DerefMut for MeterState {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.options
    }
}

impl Default for MeterState {
    fn default() -> Self {
        Self {
            options: MeterOptions::default(),
            label: None,
            variant: MeterVariant::Informative,
            size: Size::M,
            side_label: false,
            progress: 0.0,
        }
    }
}

impl MeterState {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn with_label(mut self, label: impl Into<String>) -> Self {
        let lbl = label.into();
        self.label = Some(lbl.clone());
        self.options.label = Some(lbl);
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
        self.options.variant = variant;
        self
    }

    #[must_use]
    pub fn with_size(mut self, size: Size) -> Self {
        self.size = size;
        self.options.size = size.into();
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
        view::token_color(variant_token(self.variant), theme, scale)
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::Meter
    }

    #[must_use]
    pub const fn accesskit_role(&self) -> Role {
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
        let label = self
            .label
            .as_deref()
            .map(|c| text(c).target(MeterPart::Label as u32));
        let value = text(&format!("{:.0}%", self.progress)).target(MeterPart::Value as u32);
        let bar = view::bar(
            length * self.ratio(),
            thickness(self.size, scale),
            rail_color(theme, scale),
            self.fill_color(theme, scale),
        )
        .target(MeterPart::Track as u32);
        if self.side_label {
            View::row()
                .target(MeterPart::Container as u32)
                .gap(SIDE_GAP)
                .align_center()
                .with_all(label)
                .with(bar.width(length))
                .with(value)
        } else {
            let head = View::row()
                .target(MeterPart::Header as u32)
                .between()
                .align_center()
                .with_all(label)
                .with(value);
            View::column()
                .target(MeterPart::Container as u32)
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
            MeterAction::SetProgress(progress) => {
                state.progress = clamp_progress(progress);
                state.options.value = Some(f64::from(state.progress));
            }
            MeterAction::SetVariant(variant) => {
                state.variant = variant;
                state.options.variant = variant;
            }
        }
        Effect::none()
    }
}
