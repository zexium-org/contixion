//! `BarPanelState` ウィジェット (SDD `bar-panel` 準拠)。端に置く、つかみ付きの操作の並び (ツールバー)。
//!
//! `orientation`: `vertical` は縦に、`horizontal` は横に並べる。区切りは並びと直交する。
//! 四辺の余白は `density` が決める: `extra-compact` は `spacing-85`、`compact` は `spacing-100`、
//! `regular` は `spacing-200`、`spacious` は `spacing-300`、`extra-spacious` は `spacing-350`。要素の間隔は `spacing-100`。
//! 背景は `style` が決める: `primary` は `background-layer-2-color`、`secondary` は `background-layer-1-color`。
//! 角丸 `corner-radius-700` は `isFloating` のときだけ。つかみは長辺 `size-400`、短辺 `size-75` で `gray-200`。

use std::ops::Deref;

use accesskit::Role;
pub use contixion_design_data::components::{BarPanelDensity, BarPanelOrientation, BarPanelStyle};
use contixion_design_data::components::{BarPanelOptions, BarPanelPart};

use crate::action_button::ActionButtonState;
use crate::common::{Size, token_length};
use crate::divider::{DividerOrientation, DividerState};
use crate::tokens::{Scale, Theme};
use crate::view::{self, View};

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct BarPanelState {
    options: BarPanelOptions,
    actions: Vec<ActionButtonState>,
}

impl Deref for BarPanelState {
    type Target = BarPanelOptions;

    fn deref(&self) -> &Self::Target {
        &self.options
    }
}

impl BarPanelState {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub const fn with_style(mut self, style: BarPanelStyle) -> Self {
        self.options.style = style;
        self
    }

    #[must_use]
    pub const fn with_density(mut self, density: BarPanelDensity) -> Self {
        self.options.density = density;
        self
    }

    #[must_use]
    pub const fn with_orientation(mut self, orientation: BarPanelOrientation) -> Self {
        self.options.orientation = orientation;
        self
    }

    #[must_use]
    pub const fn with_floating(mut self, floating: bool) -> Self {
        self.options.is_floating = floating;
        self
    }

    #[must_use]
    pub const fn without_drag_handle(mut self) -> Self {
        self.options.hide_drag_handle = true;
        self
    }

    #[must_use]
    pub const fn without_divider(mut self) -> Self {
        self.options.hide_divider = true;
        self
    }

    #[must_use]
    pub fn with_action(mut self, action: ActionButtonState) -> Self {
        self.actions.push(action);
        self
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::Toolbar
    }

    const fn is_vertical(&self) -> bool {
        matches!(self.options.orientation, BarPanelOrientation::Vertical)
    }

    /// 四辺の余白。
    fn inset(&self, scale: Scale) -> f32 {
        let (name, fallback) = match self.options.density {
            BarPanelDensity::ExtraCompact => ("spacing-85", 6.0),
            BarPanelDensity::Compact => ("spacing-100", 8.0),
            BarPanelDensity::Regular => ("spacing-200", 12.0),
            BarPanelDensity::Spacious => ("spacing-300", 16.0),
            BarPanelDensity::ExtraSpacious => ("spacing-350", 20.0),
        };
        token_length(name, scale, fallback)
    }

    fn fill(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        let name = match self.options.style {
            BarPanelStyle::Primary => "background-layer-2-color",
            BarPanelStyle::Secondary => "background-layer-1-color",
        };
        view::token_color(name, theme, scale)
    }

    fn drag_handle(&self, theme: Theme, scale: Scale) -> View {
        let long = token_length("size-400", scale, 24.0);
        let short = token_length("size-75", scale, 4.0);
        let (width, height) = if self.is_vertical() {
            (long, short)
        } else {
            (short, long)
        };
        View::boxed()
            .target(BarPanelPart::DragHandle as u32)
            .size(width, height)
            .radius(short / 2.0)
            .fill(view::gray(200, theme, scale))
    }

    fn actions(&self, theme: Theme, scale: Scale, gap: f32) -> View {
        let group = if self.is_vertical() {
            View::column()
        } else {
            View::row()
        };
        group
            .target(BarPanelPart::Actions as u32)
            .gap(gap)
            .with_all(self.actions.iter().map(|action| action.view(theme, scale)))
    }

    fn divider(&self, theme: Theme, scale: Scale) -> View {
        let orientation = if self.is_vertical() {
            DividerOrientation::Horizontal
        } else {
            DividerOrientation::Vertical
        };
        DividerState::new()
            .with_size(Size::S)
            .with_orientation(orientation)
            .view(theme, scale)
    }

    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let gap = token_length("spacing-100", scale, 8.0);
        let radius = if self.options.is_floating {
            token_length("corner-radius-700", scale, 10.0)
        } else {
            0.0
        };
        let container = if self.is_vertical() {
            View::column()
        } else {
            View::row()
        };
        container
            .target(BarPanelPart::Container as u32)
            .align_center()
            .gap(gap)
            .pad_all(self.inset(scale))
            .radius(radius)
            .fill(self.fill(theme, scale))
            .with_all((!self.options.hide_drag_handle).then(|| self.drag_handle(theme, scale)))
            .with(self.actions(theme, scale, gap))
            .with_all((!self.options.hide_divider).then(|| self.divider(theme, scale)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn nodes(state: &BarPanelState) -> usize {
        state.view(Theme::Light, Scale::Desktop).node_count()
    }

    #[test]
    fn hidden_parts_are_not_drawn() {
        let full = nodes(&BarPanelState::new());
        assert_eq!(nodes(&BarPanelState::new().without_drag_handle()), full - 1);
        assert_eq!(nodes(&BarPanelState::new().without_divider()), full - 1);
    }

    #[test]
    fn each_action_adds_its_nodes() {
        let one = BarPanelState::new().with_action(ActionButtonState::new().with_label("a"));
        let two = one
            .clone()
            .with_action(ActionButtonState::new().with_label("b"));
        assert!(nodes(&two) > nodes(&one));
    }

    #[test]
    fn denser_bars_have_smaller_insets() {
        let inset = |density| {
            BarPanelState::new()
                .with_density(density)
                .inset(Scale::Desktop)
        };
        let ordered = [
            BarPanelDensity::ExtraCompact,
            BarPanelDensity::Compact,
            BarPanelDensity::Regular,
            BarPanelDensity::Spacious,
            BarPanelDensity::ExtraSpacious,
        ]
        .map(inset);
        assert!(ordered.is_sorted_by(|lower, upper| lower < upper));
    }

    #[test]
    fn default_is_vertical() {
        assert!(BarPanelState::new().is_vertical());
        assert!(
            !BarPanelState::new()
                .with_orientation(BarPanelOrientation::Horizontal)
                .is_vertical()
        );
    }
}
