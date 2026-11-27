//! `SelectBoxGroup` ウィジェット (S2)。箱状の選択肢の並び。単一選択と複数選択を持つ。
//!
//! 寸法は `select-box-horizontal-*` の最小幅、最小高さ、内容までの余白。選択中の枠は
//! `select-box-selected-border-color` の 2 px。箱どうしの間隔 16 px は tokens にない (D7)。

use std::collections::BTreeSet;

use crate::tokens::{Scale, Theme};
use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_icons::IconName;

use crate::common::{Size, token_length};
use crate::view::{self, View};

const BOX_GAP: f32 = 16.0;
const SELECTED_BORDER: f32 = 2.0;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SelectBoxItem {
    pub label: String,
    pub description: Option<String>,
    pub disabled: bool,
}

impl SelectBoxItem {
    #[must_use]
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            description: None,
            disabled: false,
        }
    }

    #[must_use]
    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SelectBoxMode {
    #[default]
    Single,
    Multiple,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SelectBoxGroupState {
    pub items: Vec<SelectBoxItem>,
    pub mode: SelectBoxMode,
    selected: BTreeSet<usize>,
    disabled: bool,
}

impl SelectBoxGroupState {
    #[must_use]
    pub fn new(mode: SelectBoxMode) -> Self {
        Self {
            mode,
            ..Self::default()
        }
    }

    #[must_use]
    pub fn with_item(mut self, item: SelectBoxItem) -> Self {
        self.items.push(item);
        self
    }

    #[must_use]
    pub const fn selected(&self) -> &BTreeSet<usize> {
        &self.selected
    }

    #[must_use]
    pub const fn is_disabled(&self) -> bool {
        self.disabled
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::Group
    }

    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let font = view::font(Size::M, scale);
        let radius = token_length("corner-radius-100", scale, 4.0);
        let selected_edge = view::token_color("select-box-selected-border-color", theme, scale);
        let boxed = |index: usize, item: &SelectBoxItem| {
            let selected = self.selected.contains(&index);
            let off = self.disabled || item.disabled;
            let color = view::content_color(theme, scale, off);
            let (width, edge) = if selected {
                (SELECTED_BORDER, selected_edge)
            } else {
                (1.0, view::gray(300, theme, scale))
            };
            let head = View::row()
                .gap(8.0)
                .align_center()
                .with(View::text(item.label.as_str(), font, 700.0, color))
                .with_all(selected.then(|| View::icon(IconName::Checkmark, font * 1.2, color)));
            View::column()
                .min_width(token_length(
                    "select-box-horizontal-minimum-width",
                    scale,
                    188.0,
                ))
                .min_height(token_length(
                    "select-box-horizontal-minimum-height",
                    scale,
                    80.0,
                ))
                .pad(
                    token_length("select-box-horizontal-start-to-content", scale, 24.0),
                    token_length("select-box-horizontal-top-to-content", scale, 16.0),
                    token_length("select-box-horizontal-end-to-content", scale, 32.0),
                    token_length("select-box-horizontal-top-to-content", scale, 16.0),
                )
                .gap(token_length(
                    "select-box-horizontal-label-to-description",
                    scale,
                    2.0,
                ))
                .fill(view::gray(50, theme, scale))
                .border(width, edge)
                .radius(radius)
                .with(head)
                .with_all(
                    item.description
                        .as_deref()
                        .map(|text| View::text(text, font, 400.0, color)),
                )
        };
        View::row().gap(BOX_GAP).with_all(
            self.items
                .iter()
                .enumerate()
                .map(|(i, item)| boxed(i, item)),
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SelectBoxGroupAction {
    /// 無効な項目と範囲外は無視する。単一選択はその項目だけを選び、複数選択は反転する。
    Toggle(usize),
    Clear,
    SetDisabled(bool),
    /// 単一選択へ切り替えると、選択は先頭の 1 件だけ残る。
    SetMode(SelectBoxMode),
}

#[derive(Debug, Default, Clone, Copy)]
pub struct SelectBoxGroup;

impl Reducer for SelectBoxGroup {
    type State = SelectBoxGroupState;
    type Action = SelectBoxGroupAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            SelectBoxGroupAction::Toggle(index) => {
                let enabled =
                    !state.disabled && state.items.get(index).is_some_and(|i| !i.disabled);
                if enabled {
                    match state.mode {
                        SelectBoxMode::Single => state.selected = BTreeSet::from([index]),
                        SelectBoxMode::Multiple => {
                            if !state.selected.remove(&index) {
                                state.selected.insert(index);
                            }
                        }
                    }
                }
            }
            SelectBoxGroupAction::Clear => state.selected.clear(),
            SelectBoxGroupAction::SetDisabled(disabled) => state.disabled = disabled,
            SelectBoxGroupAction::SetMode(mode) => {
                state.mode = mode;
                if mode == SelectBoxMode::Single {
                    state.selected = state.selected.iter().next().copied().into_iter().collect();
                }
            }
        }
        Effect::none()
    }
}
