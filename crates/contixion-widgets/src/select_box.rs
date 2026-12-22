//! `SelectBox` ウィジェット (SDD `select-box` 準拠)。図、ラベル、本文を持つ選択できる箱。
//!
//! `multiple` なら activate で `is_selected` を切り替え、そうでなければ選択するだけで解除しない (解除は同じ集まりの別の箱の選択)。
//! 図 (`illustration`) は SDD が宣言しない差し込みで、状態が持つ。`hide_illustration` で隠す。
//! 枠は選択中が `select-box-selected-border-color` の 2 px、キーボードフォーカスが `focus-indicator-color` の 2 px。
//! 無効のとき `SetDisabled` 以外は無視する。

use std::ops::{Deref, DerefMut};

use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_design_data::components::{SelectBoxOptions, SelectBoxOrientation, SelectBoxPart};
use contixion_icons::IconName;

use crate::checkbox::CheckboxState;
use crate::common::{Size, token_length};
use crate::tokens::{Scale, Theme};
use crate::view::{self, Interaction, View};

const SELECTED_BORDER: f32 = 2.0;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SelectBoxState {
    pub options: SelectBoxOptions,
    pub illustration: Option<IconName>,
    pub hovered: bool,
    pub focused: bool,
    pub active: bool,
}

impl Deref for SelectBoxState {
    type Target = SelectBoxOptions;

    fn deref(&self) -> &Self::Target {
        &self.options
    }
}

impl DerefMut for SelectBoxState {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.options
    }
}

impl SelectBoxState {
    #[must_use]
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            options: SelectBoxOptions {
                label: Some(label.into()),
                ..SelectBoxOptions::default()
            },
            ..Self::default()
        }
    }

    #[must_use]
    pub fn with_body(mut self, body: impl Into<String>) -> Self {
        self.options.body = Some(body.into());
        self
    }

    #[must_use]
    pub const fn with_illustration(mut self, illustration: IconName) -> Self {
        self.illustration = Some(illustration);
        self
    }

    #[must_use]
    pub const fn is_vertical(&self) -> bool {
        matches!(self.options.orientation, SelectBoxOrientation::Vertical)
    }

    /// 複数選択なら `CheckBox`、単一選択なら `RadioButton`。
    #[must_use]
    pub const fn role(&self) -> Role {
        if self.options.multiple {
            Role::CheckBox
        } else {
            Role::RadioButton
        }
    }

    const fn interaction(&self) -> Interaction {
        Interaction {
            hovered: self.hovered,
            focused: self.focused,
            active: self.active,
        }
        .when(!self.options.is_disabled)
    }

    /// 枠の (幅, 色)。
    #[must_use]
    pub fn border(&self, theme: Theme, scale: Scale) -> (f32, [f32; 4]) {
        let state = self.interaction();
        if self.options.is_disabled {
            (
                1.0,
                view::token_color("disabled-border-color", theme, scale),
            )
        } else if state.focused {
            (SELECTED_BORDER, state.ring_color(theme, scale))
        } else if self.options.is_selected {
            (
                SELECTED_BORDER,
                view::token_color("select-box-selected-border-color", theme, scale),
            )
        } else if state.active || state.hovered {
            (1.0, view::gray(600, theme, scale))
        } else {
            (1.0, view::gray(400, theme, scale))
        }
    }

    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let disabled = self.options.is_disabled;
        let (width, edge) = self.border(theme, scale);
        let ink = view::content_color(theme, scale, disabled);
        let subdued = if disabled {
            ink
        } else {
            view::subdued_color(theme, scale)
        };
        let font = view::font(Size::M, scale);
        let vertical = self.is_vertical();
        let icon = self
            .illustration
            .filter(|_| !self.options.hide_illustration)
            .map(|name| {
                View::icon(name, if vertical { 48.0 } else { 32.0 }, ink)
                    .target(SelectBoxPart::Illustration as u32)
            });
        let text = View::column()
            .gap(token_length(
                "select-box-horizontal-label-to-description",
                scale,
                4.0,
            ))
            .target(SelectBoxPart::Content as u32)
            .with_all(self.options.label.as_deref().map(|label| {
                View::text(label, font, 700.0, ink).target(SelectBoxPart::Label as u32)
            }))
            .with_all(self.options.body.as_deref().map(|body| {
                View::text(body, font - 2.0, 400.0, subdued)
                    .target(SelectBoxPart::Description as u32)
            }));
        let checkbox = self.options.show_checkbox.then(|| {
            let mut checkbox = CheckboxState::new("");
            checkbox.options.is_selected = self.options.is_selected;
            checkbox.options.is_disabled = disabled;
            checkbox
                .view(theme, scale)
                .target(SelectBoxPart::Checkbox as u32)
        });
        let fill = if disabled {
            view::token_color("disabled-background-color", theme, scale)
        } else {
            view::token_color("gray-50", theme, scale)
        };
        let frame = if vertical {
            View::column()
                .width(token_length("select-box-horizontal-width", scale, 170.0))
                .min_height(token_length("select-box-vertical-height", scale, 170.0))
                .pad_all(token_length(
                    "select-box-vertical-edge-to-content",
                    scale,
                    16.0,
                ))
                .gap(token_length(
                    "select-box-vertical-illustration-to-label",
                    scale,
                    8.0,
                ))
        } else {
            View::row()
                .min_width(token_length(
                    "select-box-horizontal-minimum-width",
                    scale,
                    170.0,
                ))
                .min_height(token_length(
                    "select-box-horizontal-minimum-height",
                    scale,
                    48.0,
                ))
                .pad(
                    token_length("select-box-horizontal-start-to-content", scale, 16.0),
                    token_length("select-box-horizontal-top-to-content", scale, 12.0),
                    token_length("select-box-horizontal-end-to-content", scale, 16.0),
                    token_length("select-box-horizontal-top-to-content", scale, 12.0),
                )
                .gap(token_length(
                    "select-box-horizontal-illustration-to-label",
                    scale,
                    12.0,
                ))
        };
        frame
            .align_center()
            .fill(fill)
            .border(width, edge)
            .radius(token_length("corner-radius-100", scale, 8.0))
            .target(SelectBoxPart::Container as u32)
            .with_all(icon)
            .with(text.grow(1.0))
            .with_all(checkbox)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SelectBoxAction {
    /// 複数選択なら切り替え、単一選択なら選択する。
    Activate,
    SetSelected(bool),
    SetHovered(bool),
    SetFocused(bool),
    SetActive(bool),
    SetDisabled(bool),
}

#[derive(Debug, Default, Clone, Copy)]
pub struct SelectBox;

contixion_widgets_core::impl_interactive!(SelectBoxState, SelectBox, SelectBoxAction {
    set_hovered => SetHovered,
    set_active => SetActive,
    set_focused => SetFocused,
});

impl Reducer for SelectBox {
    type State = SelectBoxState;
    type Action = SelectBoxAction;

    /// `is_disabled` は `SetDisabled` 以外のすべての操作を止める。
    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            SelectBoxAction::SetDisabled(disabled) => {
                state.options.is_disabled = disabled;
                if disabled {
                    state.hovered = false;
                    state.active = false;
                }
            }
            _ if state.options.is_disabled => {}
            SelectBoxAction::Activate => {
                state.options.is_selected = !state.options.multiple || !state.options.is_selected;
            }
            SelectBoxAction::SetSelected(selected) => state.options.is_selected = selected,
            SelectBoxAction::SetHovered(hovered) => state.hovered = hovered,
            SelectBoxAction::SetFocused(focused) => state.focused = focused,
            SelectBoxAction::SetActive(active) => state.active = active,
        }
        Effect::none()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn single_activate_selects_without_toggling_off() {
        let mut state = SelectBoxState::new("A");
        SelectBox.reduce(&mut state, SelectBoxAction::Activate);
        SelectBox.reduce(&mut state, SelectBoxAction::Activate);
        assert!(state.options.is_selected);
    }

    #[test]
    fn multiple_activate_toggles() {
        let mut state = SelectBoxState::new("A");
        state.options.multiple = true;
        SelectBox.reduce(&mut state, SelectBoxAction::Activate);
        assert!(state.options.is_selected);
        SelectBox.reduce(&mut state, SelectBoxAction::Activate);
        assert!(!state.options.is_selected);
    }

    #[test]
    fn disabled_ignores_everything_but_enable() {
        let mut state = SelectBoxState::new("A");
        SelectBox.reduce(&mut state, SelectBoxAction::SetDisabled(true));
        SelectBox.reduce(&mut state, SelectBoxAction::Activate);
        SelectBox.reduce(&mut state, SelectBoxAction::SetHovered(true));
        assert!(!state.options.is_selected && !state.hovered);
    }

    #[test]
    fn role_follows_selection_mode() {
        let mut state = SelectBoxState::new("A");
        assert_eq!(state.role(), Role::RadioButton);
        state.options.multiple = true;
        assert_eq!(state.role(), Role::CheckBox);
    }

    #[test]
    fn parts_are_targeted() {
        fn targets(view: &View, out: &mut Vec<u32>) {
            if let Some(target) = view.target {
                out.push(target);
            }
            for child in &view.children {
                targets(child, out);
            }
        }
        let mut state = SelectBoxState::new("label")
            .with_body("description")
            .with_illustration(IconName::Add);
        state.options.show_checkbox = true;
        let mut found = Vec::new();
        targets(&state.view(Theme::Light, Scale::Desktop), &mut found);
        for part in [
            SelectBoxPart::Container,
            SelectBoxPart::Content,
            SelectBoxPart::Illustration,
            SelectBoxPart::Label,
            SelectBoxPart::Description,
            SelectBoxPart::Checkbox,
        ] {
            assert!(found.contains(&(part as u32)), "{part:?}");
        }
        // `focus-indicator` は枠そのもので、別のノードを持たない。
        assert!(!found.contains(&(SelectBoxPart::FocusIndicator as u32)));
    }

    #[test]
    fn selected_border_is_two_pixels() {
        let mut state = SelectBoxState::new("A");
        state.options.is_selected = true;
        assert!((state.border(Theme::Light, Scale::Desktop).0 - SELECTED_BORDER).abs() < 0.01);
    }
}
