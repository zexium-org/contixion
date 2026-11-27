//! 入力欄の中のボタン (SDD 準拠)。`InfieldButton` (任意のアイコン)、`ClearButton` (消去)、`PickerButton` (展開) を
//! `InfieldButtonKind` で表す。
//!
//! 寸法: 一辺は `component-height-{75,100,200,300}`、塗りの一辺は SDD の `size-{300,350,400,500}` (スケール不変)、
//! 欄の縁からの余白は `(side - fill) / 2`。アイコンは展開が `ui-icon-*`、他が `workflow-icon-size-*`。
//! 色は `CloseButton` と同じ `neutral-content-color-*` の状態表を使う。
//!
//! 欄の中では `field_view` を使う。塗りの一辺は `fill_side`。`Search` (消去)、`NumberField` (増減)、
//! `Picker`, `Combobox` (展開) の内部描画はこの関数で組む。増減は塗りの半分の高さで、アイコンも半分の大きさ。

use std::ops::{Deref, DerefMut};

use crate::tokens::{Scale, Theme, TokenName};
use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_design_data::components::{InFieldButtonOptions, InFieldButtonPart};
use contixion_icons::IconName;

use crate::common::{Size, resolve_length_or, token_length};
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

    /// 欄の縁からボタンまでの余白。一辺と塗りの差の半分。
    #[must_use]
    pub fn inset(&self, scale: Scale) -> f32 {
        (self.side(scale) - self.fill_side(scale)) / 2.0
    }

    /// 欄の中での塗りの一辺。SDD の `size-*` はスケールによらず一定。
    #[must_use]
    pub fn fill_side(&self, scale: Scale) -> f32 {
        let (name, fallback) = match self.size {
            Size::S => ("size-300", 16.0),
            Size::M => ("size-350", 20.0),
            Size::L => ("size-400", 24.0),
            Size::XL => ("size-500", 32.0),
        };
        token_length(name, scale, fallback)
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
        if matches!(self.kind, InfieldButtonKind::Picker) {
            let token = match self.size {
                Size::S => TokenName::UiIconSmall,
                Size::M => TokenName::UiIconMedium,
                Size::L => TokenName::UiIconLarge,
                Size::XL => TokenName::UiIconExtraLarge,
            };
            return resolve_length_or(Some(token), Theme::Light, scale, 10.0);
        }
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

    /// 背景 (SDD recipe)。静かな型は透明、無効は `disabled-background-color`、操作中 (hover・押下) は `gray-200`、それ以外は `gray-100`。
    #[must_use]
    pub fn background(&self, theme: Theme, scale: Scale) -> [f32; 4] {
        if self.quiet {
            view::CLEAR
        } else if self.disabled {
            view::token_color("disabled-background-color", theme, scale)
        } else if self.active || self.hovered {
            view::gray(200, theme, scale)
        } else {
            view::gray(100, theme, scale)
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

contixion_widgets_core::impl_interactive!(InfieldButtonState, InfieldButton, InfieldButtonAction {
    set_hovered => SetHovered,
    set_active => SetActive,
    set_focused => SetFocused,
});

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
