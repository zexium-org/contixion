//! ProgressBar ウィジェット (SWC 準拠)。

use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_layout::{AUTO, Align, Axis, LayoutKind, LayoutNode};
use contixion_tokens::{Scale, Theme, token_by_name};

use crate::common::{Size, resolve_color_or, resolve_length_or};

#[derive(Debug, Clone, PartialEq)]
pub struct ProgressBarState {
    pub value: Option<f32>,
    pub min: f32,
    pub max: f32,
    pub size: Size,
    pub label: Option<String>,
    pub show_value_label: bool,
}

impl Default for ProgressBarState {
    fn default() -> Self {
        Self {
            value: Some(0.0),
            min: 0.0,
            max: 1.0,
            size: Size::M,
            label: None,
            show_value_label: false,
        }
    }
}

impl ProgressBarState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_value(mut self, value: f32) -> Self {
        self.value = Some(value.clamp(self.min, self.max));
        self
    }

    pub fn indeterminate() -> Self {
        Self {
            value: None,
            ..Self::default()
        }
    }

    pub fn is_indeterminate(&self) -> bool {
        self.value.is_none()
    }

    pub fn progress_ratio(&self) -> f32 {
        self.value.map_or(0.0, |v| {
            if (self.max - self.min).abs() < f32::EPSILON {
                0.0
            } else {
                ((v - self.min) / (self.max - self.min)).clamp(0.0, 1.0)
            }
        })
    }

    pub fn thickness(&self, scale: Scale) -> f32 {
        let token = match self.size {
            Size::S => token_by_name("progress-bar-thickness-small"),
            Size::M => token_by_name("progress-bar-thickness-medium"),
            Size::L => token_by_name("progress-bar-thickness-large"),
            Size::XL => token_by_name("progress-bar-thickness-extra-large"),
        };
        resolve_length_or(token, Theme::Light, scale, 4.0)
    }

    pub fn min_width(&self, scale: Scale) -> f32 {
        resolve_length_or(
            token_by_name("progress-bar-minimum-width"),
            Theme::Light,
            scale,
            48.0,
        )
    }

    pub fn max_width(&self, scale: Scale) -> f32 {
        resolve_length_or(
            token_by_name("progress-bar-maximum-width"),
            Theme::Light,
            scale,
            768.0,
        )
    }

    pub fn track_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        resolve_color_or(
            token_by_name("gray-300"),
            theme,
            scale,
            [0.8, 0.8, 0.8, 1.0],
        )
    }

    pub fn fill_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        resolve_color_or(
            token_by_name("accent-background-color-default"),
            theme,
            scale,
            [0.15, 0.45, 0.9, 1.0],
        )
    }

    pub fn layout_node(&self, scale: Scale) -> LayoutNode {
        let t = self.thickness(scale);
        let min_w = self.min_width(scale);
        let max_w = self.max_width(scale);

        LayoutNode {
            kind: LayoutKind::Stack as u32,
            axis: Axis::Column as u32,
            align: Align::Start as u32,
            size: [AUTO, t],
            min: [min_w, t],
            max: [max_w, t],
            ..LayoutNode::default()
        }
    }

    pub fn accesskit_role(&self) -> Role {
        Role::ProgressIndicator
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum ProgressBarAction {
    SetValue(Option<f32>),
}

#[derive(Debug, Default, Clone, Copy)]
pub struct ProgressBar;

impl Reducer for ProgressBar {
    type State = ProgressBarState;
    type Action = ProgressBarAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            ProgressBarAction::SetValue(val) => {
                state.value = val.map(|v| v.clamp(state.min, state.max));
            }
        }
        Effect::none()
    }
}
