//! `SwatchGroup` ウィジェット (SDD 準拠)。

use std::ops::{Deref, DerefMut};

use accesskit::Role;
use contixion_core::{Effect, Reducer};
#[allow(unused_imports)]
pub use contixion_design_data::components::{
    SwatchGroupCornerRadius, SwatchGroupDensity, SwatchGroupOptions, SwatchGroupPart,
    SwatchGroupSelectionMode, SwatchGroupSize, SwatchGroupSlot,
};
use contixion_tokens::{Scale, Theme, TokenName, TokenValue, resolve};

use crate::Size;
use crate::common::resolve_color_or;
use crate::swatch::{SwatchCornerRounding, SwatchOptions, SwatchState};
use crate::view::View;

impl From<Size> for SwatchGroupSize {
    fn from(s: Size) -> Self {
        match s {
            Size::S => SwatchGroupSize::S,
            Size::M => SwatchGroupSize::M,
            Size::L | Size::XL => SwatchGroupSize::L,
        }
    }
}

impl From<SwatchGroupSize> for Size {
    fn from(s: SwatchGroupSize) -> Self {
        match s {
            SwatchGroupSize::Xs | SwatchGroupSize::S => Size::S,
            SwatchGroupSize::M => Size::M,
            SwatchGroupSize::L => Size::L,
        }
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

#[derive(Debug, Clone, PartialEq)]
pub struct SwatchGroupState {
    pub options: SwatchGroupOptions,
    pub items: Vec<SwatchGroupItem>,
    pub selected: Option<String>,
    pub size: Size,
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

impl Default for SwatchGroupState {
    fn default() -> Self {
        Self {
            options: SwatchGroupOptions::default(),
            items: Vec::new(),
            selected: None,
            size: Size::M,
            disabled: false,
        }
    }
}

impl SwatchGroupState {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn swatch_size(&self, scale: Scale) -> f32 {
        let tok = match self.size {
            Size::S => TokenName::SwatchSizeSmall,
            Size::M => TokenName::SwatchSizeMedium,
            Size::L | Size::XL => TokenName::SwatchSizeLarge,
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
                let mut s_opts = SwatchOptions::default();
                s_opts.corner_rounding = rounding;
                s_opts.size = self.size.into();
                s_opts.is_selected = self.selected.as_deref() == Some(item.value.as_str());
                s_opts.is_disabled = self.disabled;
                SwatchState {
                    options: s_opts,
                    color: item.color,
                    selected: self.selected.as_deref() == Some(item.value.as_str()),
                    disabled: self.disabled,
                    size: self.size,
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
