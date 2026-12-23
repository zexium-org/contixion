//! `SwatchGroup` ウィジェット (SDD 準拠)。

use contixion_design_data::components::SwatchGroupSelectionMode;
use std::ops::{Deref, DerefMut};

use crate::tokens::{Scale, Theme, TokenName, TokenValue, resolve};
use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_design_data::components::{
    SwatchGroupCornerRadius, SwatchGroupDensity, SwatchGroupOptions, SwatchGroupPart,
    SwatchGroupSize,
};

use crate::common::resolve_color_or;
use crate::swatch::{SwatchCornerRounding, SwatchOptions, SwatchSize, SwatchState};
use crate::view::View;

const fn swatch_size_of(size: SwatchGroupSize) -> SwatchSize {
    match size {
        SwatchGroupSize::Xs => SwatchSize::Xs,
        SwatchGroupSize::S => SwatchSize::S,
        SwatchGroupSize::M => SwatchSize::M,
        SwatchGroupSize::L => SwatchSize::L,
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct SwatchGroupItem {
    pub value: String,
    pub color: [f32; 4],
}

impl SwatchGroupItem {
    #[must_use]
    pub fn new(value: impl Into<String>, color: [f32; 4]) -> Self {
        Self {
            value: value.into(),
            color,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct SwatchGroupState {
    pub options: SwatchGroupOptions,
    pub items: Vec<SwatchGroupItem>,
    pub selected: Option<String>,
    pub disabled: bool,
}

impl Deref for SwatchGroupState {
    type Target = SwatchGroupOptions;
    fn deref(&self) -> &Self::Target {
        &self.options
    }
}

impl DerefMut for SwatchGroupState {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.options
    }
}

impl SwatchGroupState {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn with_options(mut self, options: SwatchGroupOptions) -> Self {
        self.options = options;
        self
    }

    #[must_use]
    pub fn with_item(mut self, item: SwatchGroupItem) -> Self {
        self.items.push(item);
        self
    }

    #[must_use]
    pub fn with_items(mut self, items: impl IntoIterator<Item = SwatchGroupItem>) -> Self {
        self.items = items.into_iter().collect();
        self
    }

    #[must_use]
    pub fn with_selected(mut self, value: impl Into<String>) -> Self {
        self.selected = Some(value.into());
        self
    }

    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    #[must_use]
    pub const fn with_allows_empty_selection(mut self, allows: bool) -> Self {
        self.options.allows_empty_selection = allows;
        self
    }

    #[must_use]
    pub const fn with_enable_selection(mut self, enabled: bool) -> Self {
        self.options.enable_selection = enabled;
        self
    }

    #[must_use]
    pub const fn with_corner_radius(mut self, radius: SwatchGroupCornerRadius) -> Self {
        self.options.corner_radius = radius;
        self
    }

    #[must_use]
    pub const fn with_density(mut self, density: SwatchGroupDensity) -> Self {
        self.options.density = density;
        self
    }

    #[must_use]
    pub const fn with_selection_mode(mut self, mode: SwatchGroupSelectionMode) -> Self {
        self.options.selection_mode = mode;
        self
    }

    #[must_use]
    pub fn with_size(mut self, size: impl Into<SwatchGroupSize>) -> Self {
        self.options.size = size.into();
        self
    }

    #[must_use]
    pub fn swatch_size(&self, scale: Scale) -> f32 {
        let tok = match self.size {
            SwatchGroupSize::Xs | SwatchGroupSize::S => TokenName::SwatchSizeSmall,
            SwatchGroupSize::M => TokenName::SwatchSizeMedium,
            SwatchGroupSize::L => TokenName::SwatchSizeLarge,
        };
        match resolve(tok, Theme::Light, scale) {
            Some(TokenValue::Length(v)) => v,
            _ => 32.0,
        }
    }

    #[must_use]
    pub fn border_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        resolve_color_or(
            Some(TokenName::SwatchBorderColor),
            theme,
            scale,
            [0.0, 0.0, 0.0, 1.0],
        )
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::Group
    }

    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let gap = match self.options.density {
            SwatchGroupDensity::Compact => 4.0,
            SwatchGroupDensity::Regular => 8.0,
            SwatchGroupDensity::Spacious => 12.0,
        };
        let rounding = match self.options.corner_radius {
            SwatchGroupCornerRadius::None => SwatchCornerRounding::None,
            SwatchGroupCornerRadius::Full => SwatchCornerRounding::Full,
            SwatchGroupCornerRadius::Partial => SwatchCornerRounding::Partial,
        };
        View::row()
            .target(SwatchGroupPart::Container as u32)
            .gap(gap)
            .with_all(self.items.iter().map(|item| {
                let s_opts = SwatchOptions {
                    corner_rounding: rounding,
                    size: swatch_size_of(self.options.size),
                    is_selected: self.selected.as_deref() == Some(item.value.as_str()),
                    is_disabled: self.disabled,
                    ..Default::default()
                };
                SwatchState {
                    options: s_opts,
                    color: item.color,
                    ..SwatchState::default()
                }
                .view(theme, scale)
            }))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SwatchGroupAction {
    Select(String),
    ClearSelection,
}

pub struct SwatchGroup;

impl Reducer for SwatchGroup {
    type State = SwatchGroupState;
    type Action = SwatchGroupAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            SwatchGroupAction::Select(val) => {
                if !state.disabled {
                    state.selected = Some(val);
                }
            }
            SwatchGroupAction::ClearSelection => {
                if !state.disabled {
                    state.selected = None;
                }
            }
        }
        Effect::none()
    }
}
