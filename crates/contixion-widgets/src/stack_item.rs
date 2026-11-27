//! `StackItemState` ウィジェット (SDD `stack-item` 準拠)。list-view と tree-view が共有する 1 行の部品。
//!
//! 並びは チェックボックス、先頭の視覚 (アイコンまたはサムネイル)、ラベル、操作。
//! 余白: 左右は `list-item-padding-horizontal`、上下は `stack-item-minimum-padding-vertical`、
//! 要素の間隔は `base-gap-medium`、ラベルの最小幅は `stack-item-header-minimum-width`。
//! 背景: 選択なしは押下・キーボードフォーカス・ホバーで `stack-item-background-color-*`、既定は塗らない。
//! 選択ありは既定を含めて `stack-item-selected-background-color-*`。
//! 無効のとき操作の状態は無視する (SDD の解決手順 1〜2)。操作は最大 `MAX_ACTIONS` 件。
//! `drag-handle` と `drill-in-chevron` は visuals の子になく、描かない。`selectionStyle` はチェックボックスだけ描く。

use std::ops::Deref;

use accesskit::Role;
use contixion_core::{Effect, Reducer};
use contixion_design_data::components::{StackItemOptions, StackItemPart};
pub use contixion_design_data::components::{StackItemSelectionStyle, StackItemVisual};
use contixion_icons::IconName;

use crate::action_button::ActionButtonState;
use crate::checkbox::CheckboxState;
use crate::common::{Size, token_length};
use crate::thumbnail::ThumbnailState;
use crate::tokens::{Scale, Theme};
use crate::view::{self, Interaction, View};

/// SDD の `actions` スロットの上限 (`max`)。
const MAX_ACTIONS: usize = 3;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct StackItemState {
    options: StackItemOptions,
    pub label: String,
    pub description: Option<String>,
    icon: Option<IconName>,
    actions: Vec<ActionButtonState>,
    interaction: Interaction,
}

impl Deref for StackItemState {
    type Target = StackItemOptions;

    fn deref(&self) -> &Self::Target {
        &self.options
    }
}

impl StackItemState {
    #[must_use]
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            ..Self::default()
        }
    }

    #[must_use]
    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// 先頭の視覚をアイコンにする。
    #[must_use]
    pub const fn with_icon(mut self, icon: IconName) -> Self {
        self.options.visual = Some(StackItemVisual::Icon);
        self.icon = Some(icon);
        self
    }

    /// 先頭の視覚をサムネイルにする。
    #[must_use]
    pub const fn with_thumbnail(mut self) -> Self {
        self.options.visual = Some(StackItemVisual::Thumbnail);
        self
    }

    #[must_use]
    pub const fn with_selection_style(mut self, style: StackItemSelectionStyle) -> Self {
        self.options.selection_style = Some(style);
        self
    }

    #[must_use]
    pub const fn with_selected(mut self, selected: bool) -> Self {
        self.options.is_selected = selected;
        self
    }

    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.options.is_disabled = disabled;
        self
    }

    /// 操作を足す。`MAX_ACTIONS` を超える分は無視する。
    #[must_use]
    pub fn with_action(mut self, action: ActionButtonState) -> Self {
        if self.actions.len() < MAX_ACTIONS {
            self.actions.push(action);
        }
        self
    }

    /// 実効の操作状態。無効なら操作なし。
    #[must_use]
    pub const fn interaction(&self) -> Interaction {
        self.interaction.when(!self.options.is_disabled)
    }

    #[must_use]
    pub const fn role(&self) -> Role {
        Role::ListItem
    }

    fn fill(&self, interaction: Interaction, theme: Theme, scale: Scale) -> [f32; 4] {
        let suffix = if interaction.active {
            "down"
        } else if interaction.focused {
            "key-focus"
        } else if interaction.hovered {
            "hover"
        } else {
            "default"
        };
        let name = match (self.options.is_selected, suffix) {
            (false, "default") => return [0.0; 4],
            (false, _) => format!("stack-item-background-color-{suffix}"),
            (true, _) => format!("stack-item-selected-background-color-{suffix}"),
        };
        view::token_color(&name, theme, scale)
    }

    /// チェックボックス、アイコン、サムネイルのうち、先頭に置くもの。
    fn leading(&self, content: [f32; 4], theme: Theme, scale: Scale) -> Vec<View> {
        let checkbox = matches!(
            self.options.selection_style,
            Some(StackItemSelectionStyle::Checkbox)
        )
        .then(|| {
            let mut checkbox = CheckboxState::new("");
            checkbox.options.is_selected = self.options.is_selected;
            checkbox.options.is_disabled = self.options.is_disabled;
            View::row()
                .target(StackItemPart::Checkbox as u32)
                .with(checkbox.view(theme, scale))
        });
        let visual = match self.options.visual {
            Some(StackItemVisual::Icon) => self.icon.map(|name| {
                View::icon(
                    name,
                    token_length("workflow-icon-size-100", scale, 20.0),
                    content,
                )
                .target(StackItemPart::Icon as u32)
            }),
            Some(StackItemVisual::Thumbnail) => Some(
                View::row().target(StackItemPart::Thumbnail as u32).with(
                    ThumbnailState::new(self.label.as_str(), view::gray(300, theme, scale))
                        .with_disabled(self.options.is_disabled)
                        .view(theme, scale),
                ),
            ),
            None => None,
        };
        checkbox.into_iter().chain(visual).collect()
    }

    fn label_column(&self, content: [f32; 4], theme: Theme, scale: Scale) -> View {
        View::column()
            .grow(1.0)
            .min_width(token_length(
                "stack-item-header-minimum-width",
                scale,
                200.0,
            ))
            .with(
                View::text(&self.label, view::font(Size::M, scale), 400.0, content)
                    .target(StackItemPart::Label as u32),
            )
            .with_all(self.description.as_ref().map(|description| {
                View::text(
                    description,
                    token_length("font-size-75", scale, 12.0),
                    400.0,
                    view::subdued_color(theme, scale),
                )
                .target(StackItemPart::Description as u32)
            }))
    }

    fn actions(&self, theme: Theme, scale: Scale, gap: f32) -> Option<View> {
        (!self.actions.is_empty()).then(|| {
            View::row()
                .target(StackItemPart::Actions as u32)
                .align_center()
                .gap(gap)
                .with_all(self.actions.iter().map(|action| {
                    let mut action = action.clone();
                    action.options.is_quiet = true;
                    action.options.is_disabled |= self.options.is_disabled;
                    action.view(theme, scale)
                }))
        })
    }

    #[must_use]
    pub fn view(&self, theme: Theme, scale: Scale) -> View {
        let interaction = self.interaction();
        let content = interaction.content_color(theme, scale, self.options.is_disabled);
        let padding_x = token_length("list-item-padding-horizontal", scale, 6.0);
        let padding_y = token_length("stack-item-minimum-padding-vertical", scale, 8.0);
        let gap = token_length("base-gap-medium", scale, 6.0);
        View::row()
            .target(StackItemPart::Container as u32)
            .align_center()
            .gap(gap)
            .pad(padding_x, padding_y, padding_x, padding_y)
            .fill(self.fill(interaction, theme, scale))
            .border(view::RING_WIDTH, interaction.ring_color(theme, scale))
            .with_all(self.leading(content, theme, scale))
            .with(self.label_column(content, theme, scale))
            .with_all(self.actions(theme, scale, gap))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StackItemAction {
    SetSelected(bool),
    ToggleSelected,
    SetDisabled(bool),
    SetHovered(bool),
    SetFocused(bool),
    SetActive(bool),
}

#[derive(Debug, Default, Clone, Copy)]
pub struct StackItem;

contixion_widgets_core::impl_interactive!(StackItemState, StackItem, StackItemAction {
    set_hovered => SetHovered,
    set_active => SetActive,
    set_focused => SetFocused,
});

impl Reducer for StackItem {
    type State = StackItemState;
    type Action = StackItemAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            StackItemAction::SetSelected(selected) => state.options.is_selected = selected,
            StackItemAction::ToggleSelected => state.options.is_selected ^= true,
            StackItemAction::SetDisabled(disabled) => state.options.is_disabled = disabled,
            StackItemAction::SetHovered(hovered) => state.interaction.hovered = hovered,
            StackItemAction::SetFocused(focused) => state.interaction.focused = focused,
            StackItemAction::SetActive(active) => state.interaction.active = active,
        }
        Effect::none()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn nodes(state: &StackItemState) -> usize {
        state.view(Theme::Light, Scale::Desktop).node_count()
    }

    fn reduced(state: &mut StackItemState, action: StackItemAction) {
        let _ = StackItem.reduce(state, action);
    }

    #[test]
    fn toggle_twice_restores_selection() {
        let mut state = StackItemState::new("t");
        reduced(&mut state, StackItemAction::ToggleSelected);
        assert!(state.is_selected);
        reduced(&mut state, StackItemAction::ToggleSelected);
        assert!(!state.is_selected);
    }

    #[test]
    fn disabled_hides_interaction_without_losing_it() {
        let mut state = StackItemState::new("t");
        reduced(&mut state, StackItemAction::SetHovered(true));
        assert!(state.interaction().hovered);
        reduced(&mut state, StackItemAction::SetDisabled(true));
        assert!(!state.interaction().hovered);
        reduced(&mut state, StackItemAction::SetDisabled(false));
        assert!(state.interaction().hovered);
    }

    #[test]
    fn actions_are_capped() {
        let state = (0..MAX_ACTIONS + 2).fold(StackItemState::new("t"), |state, _| {
            state.with_action(ActionButtonState::new().with_label("a"))
        });
        assert_eq!(state.actions.len(), MAX_ACTIONS);
    }

    #[test]
    fn leading_parts_add_nodes() {
        let plain = nodes(&StackItemState::new("t"));
        let checkbox =
            StackItemState::new("t").with_selection_style(StackItemSelectionStyle::Checkbox);
        assert!(nodes(&checkbox) > plain);
        assert!(nodes(&StackItemState::new("t").with_icon(IconName::Add)) > plain);
        assert!(nodes(&StackItemState::new("t").with_thumbnail()) > plain);
    }

    #[test]
    fn highlight_draws_no_checkbox() {
        let highlight =
            StackItemState::new("t").with_selection_style(StackItemSelectionStyle::Highlight);
        assert_eq!(nodes(&highlight), nodes(&StackItemState::new("t")));
    }

    #[test]
    fn only_selected_rows_are_filled_at_rest() {
        let fill = |state: &StackItemState| {
            state.fill(state.interaction(), Theme::Light, Scale::Desktop)[3]
        };
        assert!(fill(&StackItemState::new("t")).abs() < f32::EPSILON);
        assert!(fill(&StackItemState::new("t").with_selected(true)) > 0.0);
    }
}
