//! `StandardPanelState` ウィジェット (SDD `standard-panel` 準拠)。関連する内容と操作をまとめる容器。
//!
//! 余白は `density` が決める: `compact` は `spacing-200`、`regular` は `spacing-300`、`spacious` は `spacing-400`。
//! 上の余白はつかみが見えるとき `spacing-100`。要素の間隔は `spacing-100`。
//! 背景は `style` が決める: `primary` は `background-layer-2-color`、`secondary` は `background-layer-1-color`。
//! 角丸 `corner-radius-700` は `floating` と `dragged` だけ。つかみの色は `dragged` のとき `standard-panel-gripper-color-drag`。
//! `back-button` は SDD に表示の option がないため描かない。

use std::ops::Deref;

use accesskit::Role;
use contixion_core::{Effect, Reducer};
pub use contixion_design_data::components::{StandardPanelDensity, StandardPanelStyle};
use contixion_design_data::components::{StandardPanelOptions, StandardPanelPart};

use crate::close_button::CloseButtonState;
use crate::common::token_length;
use crate::divider::DividerState;
use crate::tokens::{Scale, Theme};
use crate::view::{self, View};

/// 内容領域の寸法。SDD に寸法のトークンがなく、visuals の placeholder (Figma の slot、regular) に従う。
const CONTENT_SIZE: [f32; 2] = [228.0, 328.0];

/// SDD の option `type`。Rust の予約語と衝突するため、生成型の外に持つ。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StandardPanelType {
    /// 他の面と並べて固定する。
    #[default]
    Anchored,
    /// 固定を外して浮かせる。
    Floating,
    /// 移動中。
    Dragged,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StandardPanelState {
    options: StandardPanelOptions,
    placement: StandardPanelType,
    open: bool,
}

impl Deref for StandardPanelState {
    type Target = StandardPanelOptions;

    fn deref(&self) -> &Self::Target {
        &self.options
    }
}

impl StandardPanelState {
    /// 開いた状態。`label` は題名。
    #[must_use]
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            options: StandardPanelOptions {
                label: Some(label.into()),
                ..StandardPanelOptions::default()
            },
            placement: StandardPanelType::default(),
            open: true,
        }
    }

    #[must_use]
    pub const fn with_density(mut self, density: StandardPanelDensity) -> Self {
        self.options.density = density;
        self
    }

    #[must_use]
    pub const fn with_style(mut self, style: StandardPanelStyle) -> Self {
        self.options.style = style;
        self
    }

    #[must_use]
    pub const fn with_placement(mut self, placement: StandardPanelType) -> Self {
        self.placement = placement;
        self
    }

    #[must_use]
    pub const fn without_drag_handle(mut self) -> Self {
        self.options.hide_drag_handle = true;
        self
    }

    #[must_use]
    pub const fn without_close_button(mut self) -> Self {
        self.options.hide_close_button = true;
        self
    }

    #[must_use]
    pub const fn without_divider(mut self) -> Self {
        self.options.hide_divider = true;
        self
    }

    #[must_use]
    pub const fn is_open(&self) -> bool {
        self.open
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::Group
    }

    /// 左右と下の余白。
    fn inset(&self, scale: Scale) -> f32 {
        let (name, fallback) = match self.options.density {
            StandardPanelDensity::Compact => ("spacing-200", 12.0),
            StandardPanelDensity::Regular => ("spacing-300", 16.0),
            StandardPanelDensity::Spacious => ("spacing-400", 24.0),
        };
        token_length(name, scale, fallback)
    }

    fn top_inset(&self, scale: Scale) -> f32 {
        if self.options.hide_drag_handle {
            self.inset(scale)
        } else {
            token_length("spacing-100", scale, 8.0)
        }
    }

    fn radius(&self, scale: Scale) -> f32 {
        match self.placement {
            StandardPanelType::Anchored => 0.0,
            StandardPanelType::Floating | StandardPanelType::Dragged => {
                token_length("corner-radius-700", scale, 10.0)
            }
        }
    }

    fn fill(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        let name = match self.options.style {
            StandardPanelStyle::Primary => "background-layer-2-color",
            StandardPanelStyle::Secondary => "background-layer-1-color",
        };
        view::token_color(name, theme, scale)
    }

    fn drag_handle(&self, theme: Theme, scale: Scale) -> View {
        let name = match self.placement {
            StandardPanelType::Dragged => "standard-panel-gripper-color-drag",
            StandardPanelType::Anchored | StandardPanelType::Floating => {
                "standard-panel-gripper-color"
            }
        };
        let thickness = token_length("size-75", scale, 4.0);
        View::row().justify_center().with(
            View::boxed()
                .target(StandardPanelPart::DragHandle as u32)
                .size(token_length("size-400", scale, 24.0), thickness)
                .radius(thickness / 2.0)
                .fill(view::token_color(name, theme, scale)),
        )
    }

    fn header_area(&self, theme: Theme, scale: Scale, gap: f32) -> View {
        let title = self.label.as_deref().map_or_else(
            || View::boxed().grow(1.0),
            |label| {
                View::text(
                    label,
                    token_length("font-size-200", scale, 16.0),
                    700.0,
                    view::content_color(theme, scale, false),
                )
                .target(StandardPanelPart::Title as u32)
                .grow(1.0)
            },
        );
        View::row()
            .target(StandardPanelPart::HeaderArea as u32)
            .align_center()
            .gap(gap)
            .with(title)
            .with_all((!self.options.hide_close_button).then(|| {
                View::row()
                    .target(StandardPanelPart::CloseButton as u32)
                    .with(CloseButtonState::new().view(theme, scale))
            }))
    }

    /// 容器。`content` は内容領域へ置く。閉じていれば空。
    #[must_use]
    pub fn view_with(&self, theme: Theme, scale: Scale, content: View) -> View {
        if !self.open {
            return View::empty();
        }
        let inset = self.inset(scale);
        let gap = token_length("spacing-100", scale, 8.0);
        View::column()
            .target(StandardPanelPart::Container as u32)
            .stretch()
            .gap(gap)
            .pad(inset, self.top_inset(scale), inset, inset)
            .radius(self.radius(scale))
            .fill(self.fill(theme, scale))
            .with_all((!self.options.hide_drag_handle).then(|| self.drag_handle(theme, scale)))
            .with(self.header_area(theme, scale, gap))
            .with_all((!self.options.hide_divider).then(|| DividerState::new().view(theme, scale)))
            .with(
                View::column()
                    .target(StandardPanelPart::Content as u32)
                    .with(content),
            )
    }

    /// 空の内容領域 (`CONTENT_SIZE`) を持つ容器。
    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        self.view_with(
            theme,
            scale,
            View::boxed().size(CONTENT_SIZE[0], CONTENT_SIZE[1]),
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StandardPanelAction {
    Open,
    /// 閉じるボタン。閉じる。
    Close,
}

#[derive(Debug, Default, Clone, Copy)]
pub struct StandardPanel;

impl Reducer for StandardPanel {
    type State = StandardPanelState;
    type Action = StandardPanelAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        state.open = matches!(action, StandardPanelAction::Open);
        Effect::none()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn nodes(state: &StandardPanelState) -> usize {
        state.view(Theme::Light, Scale::Desktop).node_count()
    }

    #[test]
    fn close_then_open() {
        let mut state = StandardPanelState::new("t");
        let _ = StandardPanel.reduce(&mut state, StandardPanelAction::Close);
        assert!(!state.is_open());
        let _ = StandardPanel.reduce(&mut state, StandardPanelAction::Open);
        assert!(state.is_open());
    }

    #[test]
    fn closed_draws_nothing() {
        let mut state = StandardPanelState::new("t");
        let _ = StandardPanel.reduce(&mut state, StandardPanelAction::Close);
        assert_eq!(nodes(&state), View::empty().node_count());
    }

    #[test]
    fn hidden_parts_are_not_drawn() {
        let full = nodes(&StandardPanelState::new("t"));
        assert!(nodes(&StandardPanelState::new("t").without_drag_handle()) < full);
        assert!(nodes(&StandardPanelState::new("t").without_close_button()) < full);
        assert!(nodes(&StandardPanelState::new("t").without_divider()) < full);
    }

    #[test]
    fn only_floating_and_dragged_are_rounded() {
        let radius = |placement| {
            StandardPanelState::new("t")
                .with_placement(placement)
                .radius(Scale::Desktop)
        };
        assert!(radius(StandardPanelType::Anchored).abs() < f32::EPSILON);
        assert!(radius(StandardPanelType::Floating) > 0.0);
        assert!(radius(StandardPanelType::Dragged) > 0.0);
    }

    #[test]
    fn denser_panels_have_smaller_insets() {
        let inset = |density| {
            StandardPanelState::new("t")
                .with_density(density)
                .inset(Scale::Desktop)
        };
        assert!(inset(StandardPanelDensity::Compact) < inset(StandardPanelDensity::Regular));
        assert!(inset(StandardPanelDensity::Regular) < inset(StandardPanelDensity::Spacious));
    }
}
