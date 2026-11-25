//! 入力欄の中のボタン (SDD 準拠)。`InfieldButton` (任意のアイコン)、`ClearButton` (消去)、`PickerButton` (展開) を
//! `InfieldButtonKind` で表す。
//!
//! 寸法: 一辺は `component-height-{75,100,200,300}`、欄の縁からの余白は `in-field-button-edge-to-fill-*`、
//! アイコンは `workflow-icon-size-*`。色は `CloseButton` と同じ `neutral-content-color-*` の状態表を使う。
//!
//! 欄の中では `field_view` を使う。塗りの一辺は `side - 2 * inset`。`Search` (消去)、`NumberField` (増減)、
//! `Picker`, `Combobox` (展開) の内部描画はこの関数で組む。増減は塗りの半分の高さで、アイコンも半分の大きさ。

use std::ops::{Deref, DerefMut};

use crate::tokens::{Scale, Theme};
use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_design_data::components::{InFieldButtonOptions, InFieldButtonPart};
use contixion_icons::IconName;

use crate::common::{Size, token_length};
use crate::view::{self, View};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InfieldButtonKind {
    /// 入力の消去。
    Clear,
    /// 選択肢の展開。
    Picker,
    /// 値の増加。`NumberField` の上段。
    StepUp,
    /// 値の減少。`NumberField` の下段。
    StepDown,
    /// 任意のアイコン。
    Icon(IconName),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InfieldButtonState {
    pub options: InFieldButtonOptions,
    pub kind: InfieldButtonKind,
    pub size: Size,
    pub quiet: bool,
    pub disabled: bool,
    pub hovered: bool,
    pub focused: bool,
    pub active: bool,
}

impl Deref for InfieldButtonState {
    type Target = InFieldButtonOptions;
    fn deref(&self) -> &Self::Target {
        &self.options
    }
}

impl DerefMut for InfieldButtonState {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.options
    }
}

impl InfieldButtonState {
    #[must_use]
    pub fn new(kind: InfieldButtonKind) -> Self {
        Self {
            options: InFieldButtonOptions::default(),
            kind,
            size: Size::M,
            quiet: false,
            disabled: false,
            hovered: false,
            focused: false,
            active: false,
        }
    }

    #[must_use]
    pub fn clear() -> Self {
        Self::new(InfieldButtonKind::Clear)
    }

    #[must_use]
    pub fn picker() -> Self {
        Self::new(InfieldButtonKind::Picker)
    }

    #[must_use]
    pub fn step_up() -> Self {
        Self::new(InfieldButtonKind::StepUp)
    }

    #[must_use]
    pub fn step_down() -> Self {
        Self::new(InfieldButtonKind::StepDown)
    }

    #[must_use]
    pub const fn with_size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    #[must_use]
    pub const fn icon(&self) -> IconName {
        match self.kind {
            InfieldButtonKind::Clear => IconName::Close,
            InfieldButtonKind::Picker | InfieldButtonKind::StepDown => IconName::ChevronDown,
            InfieldButtonKind::StepUp => IconName::ChevronUp,
            InfieldButtonKind::Icon(name) => name,
        }
    }

    /// ボタンの一辺。
    #[must_use]
    pub fn side(&self, scale: Scale) -> f32 {
        let (name, fallback) = match self.size {
            Size::S => ("component-height-75", 24.0),
            Size::M => ("component-height-100", 32.0),
            Size::L => ("component-height-200", 40.0),
            Size::XL => ("component-height-300", 48.0),
        };
        token_length(name, scale, fallback)
    }

    /// 欄の縁からボタンまでの余白。
    #[must_use]
    pub fn inset(&self, scale: Scale) -> f32 {
        let (name, fallback) = match self.size {
            Size::S => ("in-field-button-edge-to-fill-small", 4.0),
            Size::M => ("in-field-button-edge-to-fill-medium", 6.0),
            Size::L => ("in-field-button-edge-to-fill-large", 8.0),
            Size::XL => ("in-field-button-edge-to-fill-extra-large", 8.0),
        };
        token_length(name, scale, fallback)
    }

    /// 欄の中での塗りの一辺。
    #[must_use]
    pub fn fill_side(&self, scale: Scale) -> f32 {
        2.0f32
            .mul_add(-self.inset(scale), self.side(scale))
            .max(0.0)
    }

    /// 角丸。SDD の `corner-radius-small-size-*` (s=3, m=4, l=5, xl=6)。
    fn corner_radius(&self, scale: Scale) -> f32 {
        let (name, fallback) = match self.size {
            Size::S => ("corner-radius-small-size-small", 3.0),
            Size::M => ("corner-radius-small-size-medium", 4.0),
            Size::L => ("corner-radius-small-size-large", 5.0),
            Size::XL => ("corner-radius-small-size-extra-large", 6.0),
        };
        token_length(name, scale, fallback)
    }

    #[must_use]
    pub fn icon_size(&self, scale: Scale) -> f32 {
        let (name, fallback) = match self.size {
            Size::S => ("workflow-icon-size-75", 16.0),
            Size::M => ("workflow-icon-size-100", 20.0),
            Size::L => ("workflow-icon-size-200", 22.0),
            Size::XL => ("workflow-icon-size-300", 26.0),
        };
        token_length(name, scale, fallback)
    }

    #[must_use]
    pub fn icon_color(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        let name = if self.disabled {
            "disabled-content-color"
        } else if self.active {
            "neutral-content-color-down"
        } else if self.focused {
            "neutral-content-color-key-focus"
        } else if self.hovered {
            "neutral-content-color-hover"
        } else {
            "neutral-content-color-default"
        };
        view::token_color(name, theme, scale)
    }

    /// 背景。静かな型と、無効、操作のないときは透明。押下は `gray-300`、ホバーは `gray-200`。
    #[must_use]
    pub fn background(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        if self.disabled || self.quiet {
            view::CLEAR
        } else if self.active {
            view::gray(300, theme, scale)
        } else if self.hovered {
            view::gray(200, theme, scale)
        } else {
            view::CLEAR
        }
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::Button
    }

    #[must_use]
    pub const fn accesskit_role(&self) -> Role {
        Role::Button
    }

    /// 単独で置くときの描画。一辺は `side`。
    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let side = self.side(scale);
        self.tile(side, side, self.icon_size(scale), theme, scale)
    }

    /// 入力欄の中へ置く描画。根と子のアイコンの 2 節点。増減は塗りの半分の高さ。
    #[must_use]
    pub fn field_view(&self, theme: Theme, scale: Scale) -> View {
        let fill = self.fill_side(scale);
        match self.kind {
            InfieldButtonKind::StepUp | InfieldButtonKind::StepDown => {
                self.tile(fill, fill / 2.0, self.icon_size(scale) / 2.0, theme, scale)
            }
            InfieldButtonKind::Clear | InfieldButtonKind::Picker | InfieldButtonKind::Icon(_) => {
                self.tile(fill, fill, self.icon_size(scale), theme, scale)
            }
        }
    }

    fn tile(&self, width: f32, height: f32, glyph: f32, theme: Theme, scale: Scale) -> View {
        View::row()
            .target(InFieldButtonPart::Container as u32)
            .size(width, height)
            .radius(self.corner_radius(scale))
            .align_center()
            .justify_center()
            .fill(self.background(theme, scale))
            .with(
                View::icon(self.icon(), glyph, self.icon_color(theme, scale))
                    .target(InFieldButtonPart::Icon as u32),
            )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InfieldButtonAction {
    SetHovered(bool),
    SetFocused(bool),
    SetActive(bool),
    SetDisabled(bool),
    Click,
}

#[derive(Debug, Default, Clone, Copy)]
pub struct InfieldButton;

impl Reducer for InfieldButton {
    type State = InfieldButtonState;
    type Action = InfieldButtonAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        if let InfieldButtonAction::SetDisabled(disabled) = action {
            state.disabled = disabled;
            if disabled {
                (state.hovered, state.focused, state.active) = (false, false, false);
            }
            return Effect::none();
        }
        if state.disabled {
            return Effect::none();
        }
        match action {
            InfieldButtonAction::SetHovered(hovered) => state.hovered = hovered,
            InfieldButtonAction::SetFocused(focused) => state.focused = focused,
            InfieldButtonAction::SetActive(active) => state.active = active,
            InfieldButtonAction::Click | InfieldButtonAction::SetDisabled(_) => {}
        }
        Effect::none()
    }
}
