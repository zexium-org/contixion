//! `Meter` ウィジェット (SDD 準拠)。進捗 `0..=100` を、変種ごとの色の棒で示す。
//!
//! 不変条件: 値は常に `min_value..=max_value` (既定 `0..=100`)。更新は全て `set_progress` を通り、`NaN` は下限になる。
//! 寸法のトークンは `meter-*`。`LevelMeter` と共有する。

use std::ops::{Deref, DerefMut};

use crate::tokens::{Scale, Theme, token_by_name};
use accesskit::{Node, Role};
use contixion_core::{Effect, Reducer};
pub use contixion_design_data::components::MeterVariant;
use contixion_design_data::components::{MeterOptions, MeterPart, MeterSize};

use crate::common::{Size, impl_size_conversions, resolve_length_or};
use crate::num::{f64_f32, range_ratio};
use crate::view::{self, View};

impl_size_conversions!(MeterSize);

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

const fn variant_token(variant: MeterVariant) -> &'static str {
    match variant {
        MeterVariant::Informative => "informative-visual-color",
        MeterVariant::Positive => "positive-visual-color",
        MeterVariant::Notice => "notice-visual-color",
        MeterVariant::Negative => "negative-visual-color",
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct MeterState {
    pub options: MeterOptions,
    /// 見出しを棒の左に置く。
    pub side_label: bool,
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

impl MeterState {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn with_label(mut self, label: impl Into<String>) -> Self {
        self.options.label = Some(label.into());
        self
    }

    /// 値 (`min_value..=max_value`) を設定する。範囲外は端へ収め、`NaN` は下限にする。
    fn set_progress(&mut self, progress: f32) {
        let options = &mut self.options;
        let value = f64::from(progress);
        options.value = Some(if value.is_nan() {
            options.min_value
        } else {
            value.clamp(options.min_value, options.max_value)
        });
    }

    /// 進捗 (既定の値域では百分率) を設定する。範囲外は端へ収める。
    #[must_use]
    pub fn with_progress(mut self, progress: f32) -> Self {
        self.set_progress(progress);
        self
    }

    #[must_use]
    pub const fn with_variant(mut self, variant: MeterVariant) -> Self {
        self.options.variant = variant;
        self
    }

    #[must_use]
    pub fn with_size(mut self, size: impl Into<MeterSize>) -> Self {
        self.options.size = size.into();
        self
    }

    #[must_use]
    pub const fn with_side_label(mut self, side_label: bool) -> Self {
        self.side_label = side_label;
        self
    }

    /// 進捗 (既定の値域では百分率)。値がなければ 0。
    #[must_use]
    pub fn progress(&self) -> f32 {
        f64_f32(self.options.value.unwrap_or(0.0))
    }

    /// 進捗の比率 (`0.0..=1.0`)。
    #[must_use]
    pub fn ratio(&self) -> f32 {
        range_ratio(
            self.options.value.unwrap_or(0.0),
            self.options.min_value,
            self.options.max_value,
        )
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
        node.set_numeric_value(self.options.value.unwrap_or(0.0));
        node.set_min_numeric_value(self.options.min_value);
        node.set_max_numeric_value(self.options.max_value);
        node
    }

    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let length = width(scale);
        let size = Size::from(self.options.size);
        let fs = view::font(size, scale);
        let fg = view::content_color(theme, scale, false);
        let text = |content: &str| View::text(content, fs, 400.0, fg);
        let label = self
            .label
            .as_deref()
            .map(|c| text(c).target(MeterPart::Label as u32));
        let value = text(&format!("{:.0}%", self.progress())).target(MeterPart::Value as u32);
        let bar = view::bar(
            length * self.ratio(),
            thickness(size, scale),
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
                state.set_progress(progress);
            }
            MeterAction::SetVariant(variant) => state.options.variant = variant,
        }
        Effect::none()
    }
}
